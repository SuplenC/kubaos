//! MeteoAlarm's areas: the shapes of the areas its warnings name by `EMMA_ID`, so a place's areas
//! are found from its coordinates.
//!
//! The shapes come from MeteoAlarm's Redistribution Hub, which links the newest file (a GeoJSON
//! of about 31 MB, dated in its name). Its licence isn't stated, so it is never shipped: the
//! machine reads it once, keeps a small form of it in the cache ([`compact`], about a tenth of the
//! size), and reads it again when the hub names a newer one ([`newest`]).
//!
//! The small form keeps every point, rounded to a hundred-thousandth of a degree (about a metre),
//! so two areas that share a border still share it exactly and a place on one side is never in
//! both: no point is dropped to make it smaller.
//!
//! ```text
//! "KUBAOS-AREAS 1\n"  u32 count
//! per area: u8 len, code; u8 len, country; i32 × 4 its box (west, south, east, north);
//!           u32 len, its polygons: u32 count; per polygon u32 rings; per ring u32 points,
//!           each point's longitude and latitude from the last (the box's corner first),
//!           as zigzag varints
//! ```
//!
//! Every integer is little-endian.
//!
//! # Owns
//!
//! - Turning the GeoJSON into the small form ([`compact`]), finding a point's areas in it
//!   ([`containing`]) and the areas it holds ([`codes`]), and the newest file the hub names
//!   ([`newest`]).
//!
//! # Not here
//!
//! - Reading and keeping the file: [`super::watch`]. Where the hub is: [`super::sources`].

use std::collections::BTreeSet;

use serde::Deserialize;

use super::sources;
use crate::fetch::Point;

/// The small form's first line, with its shape's version.
const MAGIC: &[u8] = b"KUBAOS-AREAS 1\n";
/// A degree in the small form's units.
const SCALE: f64 = 100_000.0;

/// Why the areas couldn't be read.
#[derive(Debug, thiserror::Error)]
pub enum AreasError {
    #[error("reading MeteoAlarm's areas")]
    Json(#[source] serde_json::Error),
    #[error("the kept areas are cut short or in another shape")]
    Kept,
    #[error("MeteoAlarm's area {0} is a polygon in a shape this can't read")]
    Shape(String),
    #[error("MeteoAlarm's areas file holds no area")]
    Empty,
}

#[derive(Deserialize)]
struct Collection {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    properties: Properties,
    geometry: Option<AnyGeometry>,
}

#[derive(Deserialize)]
struct Properties {
    code: String,
    #[serde(default)]
    country: String,
}

/// A feature's geometry: a shape an area can be, or another kind (a point, a line), which is
/// passed over whatever its coordinates hold, or something else, which is passed over too.
#[derive(Deserialize)]
#[serde(untagged)]
enum AnyGeometry {
    Shape(Geometry),
    Other(OtherGeometry),
    Unknown(serde::de::IgnoredAny),
}

/// A geometry that isn't a shape that reads, by its kind.
#[derive(Deserialize)]
struct OtherGeometry {
    #[serde(rename = "type")]
    kind: String,
}

/// GeoJSON's shapes, as longitude and latitude.
#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum Geometry {
    Polygon(Vec<Vec<[f64; 2]>>),
    MultiPolygon(Vec<Vec<Vec<[f64; 2]>>>),
}

/// The small form of MeteoAlarm's GeoJSON `body`; a feature with no polygon is left out.
///
/// # Errors
///
/// [`AreasError::Json`] when the body isn't GeoJSON of areas, [`AreasError::Shape`] when a polygon
/// is in a shape this can't read, and [`AreasError::Empty`] when no area is left: a file changed
/// that way never takes the place of areas that read.
pub fn compact(body: &[u8]) -> Result<Vec<u8>, AreasError> {
    let collection: Collection = serde_json::from_slice(body).map_err(AreasError::Json)?;
    let mut areas = Vec::new();
    for feature in collection.features {
        let polygons = match feature.geometry {
            Some(AnyGeometry::Shape(Geometry::Polygon(polygon))) => vec![polygon],
            Some(AnyGeometry::Shape(Geometry::MultiPolygon(polygons))) => polygons,
            Some(AnyGeometry::Other(other)) if matches!(other.kind.as_str(), "Polygon" | "MultiPolygon") => {
                return Err(AreasError::Shape(feature.properties.code));
            }
            Some(AnyGeometry::Other(_) | AnyGeometry::Unknown(_)) | None => continue,
        };
        let polygons: Vec<Vec<Vec<[i32; 2]>>> = polygons
            .iter()
            .map(|rings| {
                rings
                    .iter()
                    .map(|ring| ring.iter().map(|&point| units(point)).collect())
                    .collect()
            })
            .collect();
        let Some(bounds) = bounds(&polygons) else {
            continue;
        };
        let mut shape = Vec::new();
        put_u32(&mut shape, polygons.len());
        for rings in &polygons {
            put_u32(&mut shape, rings.len());
            for ring in rings {
                put_u32(&mut shape, ring.len());
                let mut last = [bounds[0], bounds[1]];
                for &point in ring {
                    put_varint(&mut shape, point[0] - last[0]);
                    put_varint(&mut shape, point[1] - last[1]);
                    last = point;
                }
            }
        }
        let mut area = Vec::new();
        put_text(&mut area, &feature.properties.code);
        put_text(&mut area, &feature.properties.country);
        for edge in bounds {
            area.extend_from_slice(&edge.to_le_bytes());
        }
        put_u32(&mut area, shape.len());
        area.extend(shape);
        areas.push(area);
    }
    if areas.is_empty() {
        return Err(AreasError::Empty);
    }
    let mut out = MAGIC.to_vec();
    put_u32(&mut out, areas.len());
    for area in areas {
        out.extend(area);
    }
    Ok(out)
}

/// An area a point is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    /// Its `EMMA_ID`.
    pub code: String,
    /// Its country's two letters.
    pub country: String,
}

/// The areas of the small form `kept` that hold `point`.
///
/// # Errors
///
/// [`AreasError::Kept`] when `kept` is cut short or in another shape.
pub fn containing(kept: &[u8], point: Point) -> Result<Vec<Area>, AreasError> {
    let mut reader = Reader {
        bytes: kept.strip_prefix(MAGIC).ok_or(AreasError::Kept)?,
    };
    let at = units([point.longitude, point.latitude]);
    let mut found = Vec::new();
    for _ in 0..reader.u32()? {
        let code = reader.text()?;
        let country = reader.text()?;
        let bounds = [reader.i32()?, reader.i32()?, reader.i32()?, reader.i32()?];
        let len = reader.u32()? as usize;
        let shape = reader.take(len)?;
        let boxed = bounds[0] <= at[0] && at[0] <= bounds[2] && bounds[1] <= at[1] && at[1] <= bounds[3];
        if boxed && holds(shape, [bounds[0], bounds[1]], at)? {
            found.push(Area { code, country });
        }
    }
    Ok(found)
}

/// The `EMMA_ID`s of every area the small form `kept` holds a shape for: a warning naming none of
/// them can't be placed.
///
/// # Errors
///
/// [`AreasError::Kept`] when `kept` is cut short or in another shape.
pub fn codes(kept: &[u8]) -> Result<BTreeSet<String>, AreasError> {
    let mut reader = Reader {
        bytes: kept.strip_prefix(MAGIC).ok_or(AreasError::Kept)?,
    };
    let mut codes = BTreeSet::new();
    for _ in 0..reader.u32()? {
        codes.insert(reader.text()?);
        reader.text()?;
        for _ in 0..4 {
            reader.i32()?;
        }
        let len = reader.u32()? as usize;
        reader.take(len)?;
    }
    Ok(codes)
}

/// Whether the polygons in `shape`, their points counted from `corner`, hold `at`: inside a
/// polygon's outer ring and none of its holes, by the even-odd rule over all its rings.
fn holds(shape: &[u8], corner: [i32; 2], at: [i32; 2]) -> Result<bool, AreasError> {
    let mut reader = Reader { bytes: shape };
    let mut ring = Vec::new();
    for _ in 0..reader.u32()? {
        let mut inside = false;
        for _ in 0..reader.u32()? {
            ring.clear();
            let mut last = corner;
            for _ in 0..reader.u32()? {
                last = [last[0] + reader.varint()?, last[1] + reader.varint()?];
                ring.push(last);
            }
            if crosses(&ring, at) {
                inside = !inside;
            }
        }
        if inside {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a ray from `at` eastwards crosses `ring` an odd number of times.
fn crosses(ring: &[[i32; 2]], at: [i32; 2]) -> bool {
    let (x, y) = (f64::from(at[0]), f64::from(at[1]));
    let mut odd = false;
    let Some(&(mut previous)) = ring.last() else {
        return false;
    };
    for &point in ring {
        let (x1, y1) = (f64::from(previous[0]), f64::from(previous[1]));
        let (x2, y2) = (f64::from(point[0]), f64::from(point[1]));
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) * (x2 - x1) / (y2 - y1) {
            odd = !odd;
        }
        previous = point;
    }
    odd
}

/// Whether `ring`, points as latitude and longitude in degrees as a CAP polygon writes them, holds
/// `point`.
pub fn ring_holds(ring: &[(f64, f64)], point: Point) -> bool {
    let units: Vec<[i32; 2]> = ring.iter().map(|&(lat, lon)| units([lon, lat])).collect();
    crosses(&units, units_of(point))
}

fn units_of(point: Point) -> [i32; 2] {
    units([point.longitude, point.latitude])
}

/// Longitude and latitude in degrees, in the small form's units.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Degrees times 100 000 fit an i32 many times over."
)]
fn units(point: [f64; 2]) -> [i32; 2] {
    [(point[0] * SCALE).round() as i32, (point[1] * SCALE).round() as i32]
}

fn bounds(polygons: &[Vec<Vec<[i32; 2]>>]) -> Option<[i32; 4]> {
    let mut points = polygons.iter().flatten().flatten();
    let first = *points.next()?;
    Some(points.fold([first[0], first[1], first[0], first[1]], |edges, point| {
        [
            edges[0].min(point[0]),
            edges[1].min(point[1]),
            edges[2].max(point[0]),
            edges[3].max(point[1]),
        ]
    }))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "A count in the areas' file is far under u32's limit."
)]
fn put_u32(out: &mut Vec<u8>, value: usize) {
    out.extend_from_slice(&(value as u32).to_le_bytes());
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    let bytes = &text.as_bytes()[..text.len().min(255)];
    out.push(u8::try_from(bytes.len()).unwrap_or(u8::MAX));
    out.extend_from_slice(bytes);
}

fn put_varint(out: &mut Vec<u8>, value: i32) {
    let mut zigzag = ((value << 1) ^ (value >> 31)).cast_unsigned();
    while zigzag >= 0x80 {
        out.push((zigzag & 0x7f) as u8 | 0x80);
        zigzag >>= 7;
    }
    out.push(zigzag as u8);
}

/// Reads the small form from its start on.
struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], AreasError> {
        if self.bytes.len() < count {
            return Err(AreasError::Kept);
        }
        let (taken, rest) = self.bytes.split_at(count);
        self.bytes = rest;
        Ok(taken)
    }

    fn u32(&mut self) -> Result<u32, AreasError> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn i32(&mut self) -> Result<i32, AreasError> {
        let bytes = self.take(4)?;
        Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn text(&mut self) -> Result<String, AreasError> {
        let len = self.take(1)?[0] as usize;
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| AreasError::Kept)
    }

    fn varint(&mut self) -> Result<i32, AreasError> {
        let mut value: u32 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.take(1)?[0];
            value |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok((value >> 1).cast_signed() ^ -((value & 1).cast_signed()));
            }
        }
        Err(AreasError::Kept)
    }
}

/// The newest file of the areas the hub's page `body` links: its URL and its name, which carries
/// its date. Only a file in MeteoAlarm's documents' repository is taken.
pub fn newest(body: &[u8]) -> Option<(String, String)> {
    let text = String::from_utf8_lossy(body);
    let mut best: Option<(String, String)> = None;
    let mut rest = text.as_ref();
    while let Some(at) = rest.find(sources::FILES) {
        let tail = &rest[at..];
        let end = tail
            .find(|c: char| c == '"' || c == '\\' || c == '?' || c == '<' || c == ')' || c.is_whitespace())
            .unwrap_or(tail.len());
        let url = &tail[..end];
        rest = &tail[end..];
        let name = url.rsplit('/').next().unwrap_or_default();
        let is_areas = name.starts_with("MeteoAlarm_Geocodes_")
            && std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        if is_areas && best.as_ref().is_none_or(|(_, kept)| name > kept.as_str()) {
            best = Some((url.to_owned(), name.to_owned()));
        }
    }
    best
}

#[cfg(test)]
mod tests;
