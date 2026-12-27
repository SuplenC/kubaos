use iced::Point;
use iced::Rectangle;
use iced::Vector;
use iced::advanced::image;
use iced::window;

use super::Backdrop;
use super::Cast;
use super::Pixels;
use super::Raised;
use super::Snapshot;
use super::Step;
use super::Sunken;
use super::glass;
use super::lifted;
use crate::Look;
use crate::Scale;
use crate::color;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Role;

fn look(mode: Mode) -> Look {
    Look::new(mode, Scale::new(1.0))
}

#[test]
fn a_raised_part_takes_the_container_above_its_own_at_night() {
    assert_eq!(lifted(Role::SurfaceContainer, Mode::Dark), Role::SurfaceContainerHigh);
    assert_eq!(lifted(Role::SurfaceContainer, Mode::Light), Role::SurfaceContainer);
    assert_eq!(
        lifted(Role::SurfaceContainerHighest, Mode::Dark),
        Role::SurfaceContainerHighest
    );
    assert_eq!(lifted(Role::OnSurface, Mode::Dark), Role::OnSurface);
}

#[test]
fn each_step_s_ambient_layer_falls_further_and_softer_and_its_contact_layer_stays() {
    let night = look(Mode::Dark);

    let shadows: Vec<_> = Step::ALL.iter().map(|step| step.shadows(&night)).collect();

    for (at, [contact, ambient]) in shadows.iter().enumerate() {
        let step = at as f32 + 1.0;
        assert_eq!((contact.offset.y, contact.blur_radius), (0.0, 4.0));
        assert_eq!((ambient.offset.y, ambient.blur_radius), (4.0 * step, 16.0 * step));
    }
}

#[test]
fn the_layers_are_lighter_by_day() {
    let [night_contact, night_ambient] = Step::Two.shadows(&look(Mode::Dark));
    let [day_contact, day_ambient] = Step::Two.shadows(&look(Mode::Light));

    assert!((night_contact.color.a - 0.70).abs() < 1e-6);
    assert!((night_ambient.color.a - 0.80).abs() < 1e-6);
    assert!((day_contact.color.a - 0.24).abs() < 1e-6);
    assert!((day_ambient.color.a - 0.28).abs() < 1e-6);
}

#[test]
fn the_rim_is_the_colour_of_the_words() {
    let night = look(Mode::Dark);
    let day = look(Mode::Light);

    let on_a_surface = Raised::new(Step::Two, Role::SurfaceContainer);
    let toast = Raised::inverse(Step::Two);

    assert_eq!(on_a_surface.rim(&night), color::alpha(night.colors.on_surface, 0.08));
    assert_eq!(on_a_surface.rim(&day), color::alpha(day.colors.on_surface, 0.06));
    assert_eq!(toast.rim(&night), color::alpha(night.colors.surface, 0.08));
    assert_eq!(toast.fill(&night), night.colors.on_surface);
}

#[test]
fn a_field_s_edge_keeps_its_contrast_and_a_well_s_is_soft() {
    let night = look(Mode::Dark);

    assert_eq!(Sunken::INPUT.line(&night), night.colors.outline);
    assert_eq!(Sunken::SOFT.line(&night), night.outline_soft());
    assert_eq!(
        Sunken::LOCKED.line(&night),
        color::alpha(night.colors.outline, Opacity::Locked.value())
    );
}

#[test]
fn the_glass_setting_never_goes_under_its_floor() {
    let night = look(Mode::Dark);
    let day = look(Mode::Light);

    let unset = glass::<()>(&night, Radius::Surface, iced::widget::Space::new());
    let thin = glass::<()>(&night, Radius::Surface, iced::widget::Space::new()).setting(0.2);
    let thin_day = glass::<()>(&day, Radius::Surface, iced::widget::Space::new()).setting(0.2);

    assert!((unset.alpha() - Opacity::Glass.value()).abs() < 1e-6);
    assert!((thin.alpha() - Opacity::GlassFloor.value()).abs() < 1e-6);
    assert!((thin_day.alpha() - Opacity::GlassFloorDay.value()).abs() < 1e-6);
}

/// A night glass 200 by 100 at (40, 40) on a black window 280 by 180, drawn by the software
/// renderer, as RGBA rows 280 wide.
fn drawn_glass() -> Vec<u8> {
    use iced::advanced::renderer;
    use iced::advanced::renderer::Headless;
    use iced_runtime::UserInterface;
    use iced_runtime::user_interface;

    let night = look(Mode::Dark);
    let pane = iced::widget::container(iced::widget::Space::new())
        .width(200.0)
        .height(100.0);
    let view: iced::Element<'_, ()> = iced::widget::container(glass(&night, Radius::Surface, pane))
        .padding(40.0)
        .into();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        iced::Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    let mut ui = UserInterface::build(
        view,
        iced::Size::new(280.0, 180.0),
        user_interface::Cache::default(),
        &mut renderer,
    );
    ui.draw(
        &mut renderer,
        &iced::Theme::Dark,
        &renderer::Style {
            text_color: iced::Color::WHITE,
        },
        iced::mouse::Cursor::Unavailable,
    );
    renderer.screenshot(iced::Size::new(280, 180), 1.0, iced::Color::BLACK)
}

#[test]
fn the_highlight_is_a_line_along_the_top_edge() {
    let rgba = drawn_glass();
    let at = |x: usize, y: usize| {
        let i = (y * 280 + x) * 4;
        [rgba[i], rgba[i + 1], rgba[i + 2]]
    };
    let fill = at(140, 90);

    assert_ne!(at(140, 40), fill, "the top edge's row is lit");
    // Below the top row, the glass is its fill alone, in the middle and near the corners alike.
    for (x, y) in [(140, 42), (140, 60), (60, 52), (220, 52), (50, 70), (230, 70)] {
        assert_eq!(at(x, y), fill, "({x}, {y}) is the glass's fill");
    }
}

/// A snapshot at 2 of a window 200 by 100, red on its left half and blue on its right.
fn halves() -> Snapshot {
    let rgba: Vec<u8> = (0..400 * 200)
        .flat_map(|at| {
            if at % 400 < 200 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        })
        .collect();
    Snapshot::from(window::Screenshot::new(rgba, iced::Size::new(400, 200), 2.0))
}

/// The middle pixel of what the glass at `through` sees of `snapshot`.
fn seen(snapshot: &Snapshot, through: Rectangle) -> [u8; 4] {
    let image::Handle::Rgba {
        width, height, pixels, ..
    } = snapshot.under(through)
    else {
        panic!("a blurred stretch is a picture of pixels");
    };
    let at = ((height / 2 * width + width / 2) * 4) as usize;
    [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
}

#[test]
fn the_glass_sees_the_stretch_of_the_window_under_it() {
    let through = Rectangle::new(Point::new(130.0, 20.0), iced::Size::new(40.0, 60.0));

    let [red, _, blue, _] = seen(&halves(), through);

    assert!(blue > 200 && red < 40, "{red} {blue}");
}

#[test]
fn a_glass_in_a_scroll_sees_what_the_window_drew_under_it_before_the_scroll_moved() {
    let through = Rectangle::new(Point::new(130.0, 20.0), iced::Size::new(40.0, 60.0));

    let [red, _, blue, _] = seen(&halves().scrolled(Vector::new(100.0, 0.0)), through);

    assert!(red > 200 && blue < 40, "{red} {blue}");
}

#[test]
fn a_glass_rising_into_place_blurs_the_window_under_it_once() {
    let night = look(Mode::Dark);
    let snapshot = halves();
    let surface = super::Surface::<()> {
        content: iced::widget::Space::new().into(),
        paint: super::Paint {
            corner: 0.0,
            fill: night.colors.surface,
            edge: None,
            highlight: None,
            shadows: Step::Two.shadows(&night),
            scale: 1.0,
            behind: super::Behind::Window(Some(snapshot)),
            shown: 1.0,
            rise: 16.0,
        },
    };
    let kept = super::Kept::default();
    let at = |y: f32| Rectangle::new(Point::new(130.0, y), iced::Size::new(40.0, 60.0));

    let (first, through) = surface.paint.seen(&kept, at(36.0)).expect("a blurred stretch");
    assert_eq!((through.y, through.height), (20.0, 76.0));
    for y in (20_u8..36).rev() {
        let (handle, laid) = surface.paint.seen(&kept, at(f32::from(y))).expect("a blurred stretch");
        assert_eq!(handle.id(), first.id(), "blurred again at {y}");
        assert_eq!(laid, through, "the picture stays on the window as the glass rises");
    }
}

#[test]
fn a_snapshot_holds_only_what_the_window_showed() {
    let inside = Rectangle::new(Point::new(130.0, 20.0), iced::Size::new(40.0, 60.0));
    let below = Rectangle::new(Point::new(130.0, 80.0), iced::Size::new(40.0, 60.0));

    assert!(halves().holds(inside));
    assert!(!halves().holds(below));
    assert!(halves().scrolled(Vector::new(0.0, 60.0)).holds(below));
}

#[test]
fn a_part_with_its_own_fill_casts_the_glass_s_a_step_s_or_the_lifted_shadow() {
    let night = look(Mode::Dark);
    let pane = glass::<()>(&night, Radius::Content, iced::widget::Space::new());

    assert_eq!(Cast::Glass.shadows(&night), pane.paint().shadows);
    assert_eq!(Cast::Step(Step::Three).shadows(&night), Step::Three.shadows(&night));
    let [lifted, none] = Cast::Lifted.shadows(&night);
    assert_eq!((lifted.offset.y, lifted.blur_radius), (8.0, 24.0));
    assert!((lifted.color.a - 0.55).abs() < 1e-6);
    assert!(none.color.a.abs() < f32::EPSILON);
}

#[test]
fn a_flush_glass_has_square_corners_and_a_floating_one_its_own() {
    let night = look(Mode::Dark);
    let pane = || glass::<()>(&night, Radius::Content, iced::widget::Space::new());

    assert!(pane().paint().corner > 0.0);
    assert!(pane().flush().paint().corner.abs() < f32::EPSILON);
}

#[test]
fn a_glass_over_a_picture_lays_its_stretch_where_the_page_puts_the_glass() {
    let night = look(Mode::Dark);
    let pixels = Pixels {
        rgba: &[255; 16],
        width: 2,
        height: 2,
    };
    let screen = Rectangle::with_size(iced::Size::new(200.0, 100.0));
    let through = Rectangle::with_size(iced::Size::new(200.0, 40.0));
    let backdrop = Backdrop::cover(pixels, screen, through);
    let paint = glass::<()>(&night, Radius::Content, iced::widget::Space::new())
        .over(&backdrop)
        .paint();

    let scrolled = Rectangle::new(Point::new(32.0, 5000.0), through.size());

    assert_eq!(paint.placed(through, scrolled), scrolled);
}
