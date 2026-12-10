use super::Raised;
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
