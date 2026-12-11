#![allow(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]
pub mod window;

mod engine;
mod fade;
mod layer;
mod primitive;
mod settings;
mod text;

#[cfg(feature = "image")]
mod raster;

#[cfg(feature = "svg")]
mod vector;

#[cfg(feature = "geometry")]
pub mod geometry;

use iced_debug as debug;
pub use iced_graphics as graphics;
pub use iced_graphics::core;

pub use layer::Layer;
pub use primitive::Primitive;
pub use settings::Settings;

#[cfg(feature = "geometry")]
pub use geometry::Geometry;

use crate::core::renderer;
use crate::core::{
    Background, Color, Font, Pixels, Point, Rectangle, Size, Transformation,
};
use crate::engine::Engine;
use crate::graphics::Viewport;
use crate::graphics::compositor;
use crate::graphics::text::{Editor, Paragraph};

/// A [`tiny-skia`] graphics renderer for [`iced`].
///
/// [`tiny-skia`]: https://github.com/RazrFalcon/tiny-skia
/// [`iced`]: https://github.com/iced-rs/iced
#[derive(Debug)]
pub struct Renderer {
    default_font: Font,
    default_text_size: Pixels,
    layers: layer::Stack,
    engine: Engine, // TODO: Shared engine

    // KubaOS: the pixmaps faded runs are drawn into, kept between frames that fade, and the fades
    // open as the layers are recorded.
    fades: Vec<tiny_skia::Pixmap>,
    open_fades: usize,
}

impl Renderer {
    pub fn new(default_font: Font, default_text_size: Pixels) -> Self {
        Self {
            default_font,
            default_text_size,
            layers: layer::Stack::new(),
            engine: Engine::new(),
            fades: Vec::new(),
            open_fades: 0,
        }
    }

    pub fn layers(&mut self) -> &[Layer] {
        self.layers.flush();
        self.layers.as_slice()
    }

    pub fn draw(
        &mut self,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        clip_mask: &mut tiny_skia::Mask,
        viewport: &Viewport,
        damage: &[Rectangle],
        background_color: Color,
    ) {
        let scale_factor = viewport.scale_factor();

        self.layers.flush();

        for &damage_bounds in damage {
            let damage_bounds = damage_bounds * scale_factor;

            let path = tiny_skia::PathBuilder::from_rect(
                tiny_skia::Rect::from_xywh(
                    damage_bounds.x,
                    damage_bounds.y,
                    damage_bounds.width,
                    damage_bounds.height,
                )
                .expect("Create damage rectangle"),
            );

            pixels.fill_path(
                &path,
                &tiny_skia::Paint {
                    shader: tiny_skia::Shader::SolidColor(engine::into_color(
                        background_color,
                    )),
                    anti_alias: false,
                    blend_mode: tiny_skia::BlendMode::Source,
                    ..Default::default()
                },
                tiny_skia::FillRule::default(),
                tiny_skia::Transform::identity(),
                None,
            );

            draw_layers(
                &mut self.engine,
                &mut self.fades,
                self.layers.as_slice(),
                0,
                pixels,
                clip_mask,
                damage_bounds,
                scale_factor,
            );
        }

        // KubaOS: a frame nothing fades in lets the pixmaps go: each is as large as the window,
        // and a fade is seldom on.
        if self.layers.iter().all(|layer| layer.fade.is_none()) {
            self.fades.clear();
        }

        self.engine.trim();
    }

    /// KubaOS: what is drawn until [`Self::end_fade`] is drawn apart, within `bounds`, and laid
    /// over what is under it at the strength `stops` give each row: where each is down, in order,
    /// and its strength; the first's before it, the last's after it, and straight between two.
    /// So all four at one strength draw a group of widgets at that opacity, as one picture.
    pub fn start_fade(&mut self, bounds: Rectangle, stops: [(f32, f32); 4]) {
        self.open_fade(
            bounds,
            fade::Strength::Stops(fade::Axis::Down, stops),
        );
    }

    /// KubaOS: [`Self::start_fade`] with `stops` across, giving each column its strength.
    pub fn start_side_fade(
        &mut self,
        bounds: Rectangle,
        stops: [(f32, f32); 4],
    ) {
        self.open_fade(
            bounds,
            fade::Strength::Stops(fade::Axis::Across, stops),
        );
    }

    /// KubaOS: [`Self::start_fade`] with all of it whole, cut to `bounds` with its corners at
    /// `radius`.
    pub fn start_rounded(&mut self, bounds: Rectangle, radius: f32) {
        self.open_fade(bounds, fade::Strength::Rounded(bounds, radius));
    }

    fn open_fade(
        &mut self,
        bounds: Rectangle,
        strength: fade::Strength,
    ) {
        use core::Renderer as _;

        self.open_fades += 1;
        self.start_layer(bounds);

        let (layer, transformation) = self.layers.current_mut();
        layer.fade =
            Some(fade::Fade::new(strength, transformation, usize::MAX));
    }

    /// KubaOS: ends what [`Self::start_fade`] started.
    pub fn end_fade(&mut self) {
        use core::Renderer as _;

        let end = self.layers.as_slice().len();
        let (layer, _) = self.layers.current_mut();

        if let Some(fade) = &mut layer.fade {
            fade.end = end;
        }

        self.end_layer();
        self.open_fades = self.open_fades.saturating_sub(1);
    }
}

/// KubaOS: draws `layers`, the first of them the frame's `first`th, a faded run apart and then
/// over the rest.
fn draw_layers(
    engine: &mut Engine,
    spare: &mut Vec<tiny_skia::Pixmap>,
    layers: &[Layer],
    first: usize,
    pixels: &mut tiny_skia::PixmapMut<'_>,
    clip_mask: &mut tiny_skia::Mask,
    damage_bounds: Rectangle,
    scale_factor: f32,
) {
    let mut index = 0;

    while let Some(layer) = layers.get(index) {
        let layer_bounds =
            damage_bounds.intersection(&(layer.bounds * scale_factor));

        let Some(fade) = layer.fade else {
            if let Some(layer_bounds) = layer_bounds {
                engine.draw_layer(
                    layer,
                    pixels,
                    clip_mask,
                    layer_bounds,
                    scale_factor,
                );
            }

            index += 1;
            continue;
        };

        let end = (fade.end - first).min(layers.len());
        let run = &layers[index..end];

        let frame = Rectangle::with_size(Size::new(
            pixels.width() as f32,
            pixels.height() as f32,
        ));

        if let Some(bounds) = layer_bounds
            .and_then(|bounds| bounds.intersection(&frame))
            .and_then(Rectangle::snap)
        {
            let mut apart = spare
                .pop()
                .filter(|spare| {
                    spare.width() == pixels.width()
                        && spare.height() == pixels.height()
                })
                .or_else(|| {
                    tiny_skia::Pixmap::new(pixels.width(), pixels.height())
                })
                .expect("a frame has a size");

            fade::clear(&mut apart, bounds);

            // What is drawn into the fade past its bounds is never laid down.
            let within = Rectangle::<f32>::from(bounds);
            let mut into = apart.as_mut();

            engine.draw_layer(
                &run[0],
                &mut into,
                clip_mask,
                within,
                scale_factor,
            );

            draw_layers(
                engine,
                spare,
                &run[1..],
                first + index + 1,
                &mut into,
                clip_mask,
                within,
                scale_factor,
            );

            fade.lay(&apart, pixels, bounds, scale_factor);
            spare.push(apart);
        }

        index = end;
    }
}

impl Engine {
    /// Draws what `layer` holds within `layer_bounds`, in physical pixels.
    fn draw_layer(
        &mut self,
        layer: &Layer,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        clip_mask: &mut tiny_skia::Mask,
        layer_bounds: Rectangle,
        scale_factor: f32,
    ) {
        engine::adjust_clip_mask(clip_mask, layer_bounds);

        if !layer.quads.is_empty() {
            let render_span = debug::render(debug::Primitive::Quad);
            for (quad, background) in &layer.quads {
                self.draw_quad(
                    quad,
                    background,
                    Transformation::scale(scale_factor),
                    pixels,
                    clip_mask,
                    layer_bounds,
                );
            }
            render_span.finish();
        }

        if !layer.primitives.is_empty() {
            let render_span = debug::render(debug::Primitive::Triangle);

            for group in &layer.primitives {
                let Some(group_bounds) = (group.clip_bounds()
                    * scale_factor)
                    .intersection(&layer_bounds)
                else {
                    continue;
                };

                engine::adjust_clip_mask(clip_mask, group_bounds);

                for primitive in group.as_slice() {
                    self.draw_primitive(
                        primitive,
                        Transformation::scale(scale_factor)
                            * group.transformation(),
                        pixels,
                        clip_mask,
                        group_bounds,
                    );
                }

                engine::adjust_clip_mask(clip_mask, layer_bounds);
            }

            render_span.finish();
        }

        if !layer.images.is_empty() {
            let render_span = debug::render(debug::Primitive::Image);

            for image in &layer.images {
                self.draw_image(
                    image,
                    Transformation::scale(scale_factor),
                    pixels,
                    clip_mask,
                    layer_bounds,
                );
            }

            render_span.finish();
        }

        if !layer.text.is_empty() {
            let render_span = debug::render(debug::Primitive::Image);

            for group in &layer.text {
                for text in group.as_slice() {
                    self.draw_text(
                        text,
                        Transformation::scale(scale_factor)
                            * group.transformation(),
                        pixels,
                        clip_mask,
                        layer_bounds,
                    );
                }
            }

            render_span.finish();
        }
    }
}

impl core::Renderer for Renderer {
    fn start_layer(&mut self, bounds: Rectangle) {
        self.layers.push_clip(bounds);

        // KubaOS: every layer of a faded run is drawn with it, never merged out of it.
        self.layers.current_mut().0.faded = self.open_fades > 0;
    }

    fn end_layer(&mut self) {
        self.layers.pop_clip();
    }

    fn start_transformation(&mut self, transformation: Transformation) {
        self.layers.push_transformation(transformation);
    }

    fn end_transformation(&mut self) {
        self.layers.pop_transformation();
    }

    fn fill_quad(
        &mut self,
        quad: renderer::Quad,
        background: impl Into<Background>,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_quad(quad, background.into(), transformation);
    }

    fn reset(&mut self, new_bounds: Rectangle) {
        self.open_fades = 0;
        self.layers.reset(new_bounds);
    }

    fn allocate_image(
        &mut self,
        _handle: &core::image::Handle,
        callback: impl FnOnce(Result<core::image::Allocation, core::image::Error>)
        + Send
        + 'static,
    ) {
        #[cfg(feature = "image")]
        #[allow(unsafe_code)]
        // TODO: Concurrency
        callback(self.engine.raster_pipeline.load(_handle));

        #[cfg(not(feature = "image"))]
        callback(Err(core::image::Error::Unsupported));
    }
}

impl core::text::Renderer for Renderer {
    type Font = Font;
    type Paragraph = Paragraph;
    type Editor = Editor;

    const ICON_FONT: Font = Font::with_name("Iced-Icons");
    const CHECKMARK_ICON: char = '\u{f00c}';
    const ARROW_DOWN_ICON: char = '\u{e800}';
    const ICED_LOGO: char = '\u{e801}';
    const SCROLL_UP_ICON: char = '\u{e802}';
    const SCROLL_DOWN_ICON: char = '\u{e803}';
    const SCROLL_LEFT_ICON: char = '\u{e804}';
    const SCROLL_RIGHT_ICON: char = '\u{e805}';

    fn default_font(&self) -> Self::Font {
        self.default_font
    }

    fn default_size(&self) -> Pixels {
        self.default_text_size
    }

    fn fill_paragraph(
        &mut self,
        text: &Self::Paragraph,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();

        layer.draw_paragraph(
            text,
            position,
            color,
            clip_bounds,
            transformation,
        );
    }

    fn fill_editor(
        &mut self,
        editor: &Self::Editor,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_editor(editor, position, color, clip_bounds, transformation);
    }

    fn fill_text(
        &mut self,
        text: core::Text,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_text(text, position, color, clip_bounds, transformation);
    }
}

impl graphics::text::Renderer for Renderer {
    fn fill_raw(&mut self, raw: graphics::text::Raw) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_text_raw(raw, transformation);
    }
}

#[cfg(feature = "geometry")]
impl graphics::geometry::Renderer for Renderer {
    type Geometry = Geometry;
    type Frame = geometry::Frame;

    fn new_frame(&self, bounds: Rectangle) -> Self::Frame {
        geometry::Frame::new(bounds)
    }

    fn draw_geometry(&mut self, geometry: Self::Geometry) {
        let (layer, transformation) = self.layers.current_mut();

        match geometry {
            Geometry::Live {
                primitives,
                images,
                text,
                clip_bounds,
            } => {
                layer.draw_primitive_group(
                    primitives,
                    clip_bounds,
                    transformation,
                );

                for image in images {
                    layer.draw_image(image, transformation);
                }

                layer.draw_text_group(text, clip_bounds, transformation);
            }
            Geometry::Cache(cache) => {
                layer.draw_primitive_cache(
                    cache.primitives,
                    cache.clip_bounds,
                    transformation,
                );

                for image in cache.images.iter() {
                    layer.draw_image(image.clone(), transformation);
                }

                layer.draw_text_cache(
                    cache.text,
                    cache.clip_bounds,
                    transformation,
                );
            }
        }
    }
}

impl graphics::mesh::Renderer for Renderer {
    fn draw_mesh(&mut self, _mesh: graphics::Mesh) {
        log::warn!("iced_tiny_skia does not support drawing meshes");
    }

    fn draw_mesh_cache(&mut self, _cache: iced_graphics::mesh::Cache) {
        log::warn!("iced_tiny_skia does not support drawing meshes");
    }
}

#[cfg(feature = "image")]
impl core::image::Renderer for Renderer {
    type Handle = core::image::Handle;

    fn load_image(
        &self,
        handle: &Self::Handle,
    ) -> Result<core::image::Allocation, core::image::Error> {
        self.engine.raster_pipeline.load(handle)
    }

    fn measure_image(
        &self,
        handle: &Self::Handle,
    ) -> Option<crate::core::Size<u32>> {
        self.engine.raster_pipeline.dimensions(handle)
    }

    fn draw_image(
        &mut self,
        image: core::Image,
        bounds: Rectangle,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_raster(image, bounds, clip_bounds, transformation);
    }
}

#[cfg(feature = "svg")]
impl core::svg::Renderer for Renderer {
    fn measure_svg(
        &self,
        handle: &core::svg::Handle,
    ) -> crate::core::Size<u32> {
        self.engine.vector_pipeline.viewport_dimensions(handle)
    }

    fn draw_svg(
        &mut self,
        svg: core::Svg,
        bounds: Rectangle,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_svg(svg, bounds, clip_bounds, transformation);
    }
}

impl compositor::Default for Renderer {
    type Compositor = window::Compositor;
}

impl renderer::Headless for Renderer {
    async fn new(
        default_font: Font,
        default_text_size: Pixels,
        backend: Option<&str>,
    ) -> Option<Self> {
        if backend.is_some_and(|backend| {
            !["tiny-skia", "tiny_skia"].contains(&backend)
        }) {
            return None;
        }

        Some(Self::new(default_font, default_text_size))
    }

    fn name(&self) -> String {
        "tiny-skia".to_owned()
    }

    fn screenshot(
        &mut self,
        size: Size<u32>,
        scale_factor: f32,
        background_color: Color,
    ) -> Vec<u8> {
        let viewport = Viewport::with_physical_size(size, scale_factor);

        window::compositor::screenshot(self, &viewport, background_color)
    }
}
