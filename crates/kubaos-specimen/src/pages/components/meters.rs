//! The components page's "Meters and sparklines" section: the Meter and Sparkline pages'
//! (`design/mockups/src/pages/molecules/meter.ts` and `sparkline.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Meters.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Color;
use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::figure::figure;
use kubaos_ui::component::meter::Hearing;
use kubaos_ui::component::meter::Sample;
use kubaos_ui::component::meter::compact_meter;
use kubaos_ui::component::meter::live_meter;
use kubaos_ui::component::meter::meter;
use kubaos_ui::component::meter::sparkline;
use kubaos_ui::component::slider::Toggle;
use kubaos_ui::component::slider::Value;
use kubaos_ui::component::slider::slider;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::line;
use kubaos_ui::text::text;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::PANEL;
use super::samples::inset;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Meters and sparklines",
    lede: Some(
        "Readings at a glance: a reading in parts on a progress bar's track, fine, close to its limit and past it; a microphone's level as it comes, with its peak; the last minute of one as a line, placed by time; and both in the bar's pill.",
    ),
    view,
};

/// A disk's name and a processor's, long.
pub(super) const LONG: [&str; 2] = [
    "Samsung 990 Pro 2 TB, mounted at /run/media/kuba/projects",
    "AMD Ryzen 7 PRO 7840U with Radeon 780M Graphics, all 16 threads",
];

/// When every sparkline here ends, in seconds.
const END: u16 = 3600;

/// A minute of a reading, a sample a second to [`END`], whose value at a second is `shape`'s.
fn minute(shape: impl Fn(f32) -> f32) -> Vec<Sample> {
    (END - 60..=END)
        .map(|second| (f64::from(second) * 1000.0, shape(f32::from(second))))
        .collect()
}

/// A processor working, with a burst.
fn busy(second: f32) -> f32 {
    let at = second % 60.0;
    let burst = if at > 38.0 && at < 46.0 { 30.0 } else { 0.0 };
    24.0 + 14.0 * (second / 6.0).sin() + 9.0 * (second * 1.3).sin() + burst
}

/// A network's download and upload.
fn down(second: f32) -> f32 {
    (6.0 + 5.0 * (second / 4.0).sin() + 3.0 * (second * 2.1).sin()).max(0.0)
}

fn up(second: f32) -> f32 {
    (1.2 + (second / 3.0).sin()).max(0.0)
}

/// A processor's heat near its limit.
fn hot(second: f32) -> f32 {
    82.0 + 4.0 * (second / 5.0).sin() + 2.0 * (second * 1.7).sin()
}

/// `drawn` under its name and its reading, as a system monitor's card has it.
fn named<'a>(
    look: &Look,
    name: &str,
    reading: (&'static str, Color),
    drawn: Element<'a, Message>,
) -> Element<'a, Message> {
    let c = look.colors;
    let name = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(line(name, Type::Label, c.on_surface));
    let head = row(look, Space::S12)
        .center()
        .push(name)
        .push(text(reading.0, Type::Mono, reading.1));
    within(
        inset(PANEL),
        stack(look, Space::S8).width(Extent::Fill).push(head).push(drawn),
    )
}

fn meters<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let c = look.colors;
    let rest = |words| (words, c.on_surface);
    let memory = |share, cache, tint| meter(look, &[(share, tint), (cache, c.tertiary)]);
    let disk = |name| named(look, name, rest("72%"), meter(look, &[(0.72, c.primary)]));
    let live = |hearing| within(PANEL, live_meter(look, hearing));
    let held = |level, peak| live(Hearing::Held { level, peak });
    vec![
        named(look, "Memory", rest("42%"), memory(0.42, 0.18, c.primary)),
        named(look, "Memory", ("84%", c.warning), memory(0.84, 0.1, c.warning)),
        named(look, "Memory", ("93%", c.error), memory(0.93, 0.05, c.error)),
        named(look, "Memory", rest("80%"), memory(0.8, 0.4, c.primary)),
        named(look, "Memory", rest("0%"), memory(0.0, 0.0, c.primary)),
        named(look, "System", rest("38%"), meter(look, &[(0.38, c.primary)])),
        disk(LONG[0]),
        disk(translated(LONG[0])),
        held(0.46, 0.68),
        held(0.04, 0.12),
        held(0.9, 1.0),
        live(Hearing::Muted),
        live(Hearing::Disabled),
        within(
            PANEL,
            stack(look, Space::S8)
                .push(
                    slider(Icon::Mic, Value::Continuous(0.8))
                        .toggle(Toggle::new(Icon::MicOff, "Muted").hints("Mute", "Unmute"))
                        .on_icon(Message::Sample)
                        .on_change(|_| Message::Sample)
                        .compact()
                        .view(look),
                )
                .push(live_meter(
                    look,
                    Hearing::Held {
                        level: 0.46,
                        peak: 0.68,
                    },
                )),
        ),
    ]
}

fn sparklines<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let c = look.colors;
    let rest = |words| (words, c.on_surface);
    let processor = |name| named(look, name, rest("31%"), sparkline(minute(busy)).view(look));
    let cut = |seconds: usize| minute(busy).split_off(60 - seconds);
    let heat = sparkline(minute(hot)).colour(c.warning).view(look);
    let network = sparkline(minute(down)).second(minute(up)).max(0.0).view(look);
    let hottest = sparkline(minute(|second| 52.0 + busy(second) * 0.6)).colour(c.error);
    vec![
        processor("CPU"),
        processor(LONG[1]),
        processor(translated(LONG[1])),
        named(look, "Network", rest("7.4 MB/s"), network),
        named(look, "Temperature", ("84 °C", c.warning), heat),
        named(look, "CPU", ("94 °C", c.error), hottest.view(look)),
        named(look, "CPU", rest("31%"), sparkline(cut(12)).view(look)),
        named(look, "CPU", rest("–"), sparkline(cut(0)).view(look)),
    ]
}

/// What the bar's pill holds: a symbol and its reading, a small control wide.
fn in_pill<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let c = look.colors;
    let ink = c.on_surface_variant;
    let parts = |share, tint| compact_meter(look, &[(share, tint)]);
    [
        (Icon::Memory, ink, parts(0.23, c.primary)),
        (Icon::MemoryAlt, c.warning, parts(0.84, c.warning)),
        (Icon::Thermostat, c.error, parts(0.96, c.error)),
        (Icon::Memory, ink, sparkline(minute(busy)).inline().view(look)),
        (
            Icon::Thermostat,
            c.warning,
            sparkline(minute(hot)).colour(c.warning).inline().view(look),
        ),
    ]
    .into_iter()
    .map(|(glyph, ink, drawn)| {
        row(look, Space::S4)
            .center()
            .push(icon(look, glyph, IconSize::S16, ink))
            .push(drawn)
            .into()
    })
    .collect()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let readings = ["42%", "17%"].map(|words| figure(look, words, Type::Mono, look.colors.on_surface));
    let more = button("Open another tab")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .icon(Icon::Add)
        .on_press(Message::Sample)
        .view(look);
    stack(look, Space::S32)
        .push(flow(look, Space::S24, meters(look)))
        .push(flow(look, Space::S24, sparklines(look)))
        .push(flow(look, Space::S24, in_pill(look)))
        .push(row(look, Space::S24).center().extend(readings).push(more))
        .into()
}
