//! Scrolling a collapsible's header back into the view its own scroll cuts.

use std::any::Any;

use iced::Rectangle;
use iced::Task;
use iced::Vector;
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::operation::Scrollable;

use crate::motion::Motion;
use crate::scroll::Glide;

/// Scrolls the header of the collapsible `id` names back into the scroll it is in, as little as
/// shows it whole, over [`Duration::Medium`] on [`Easing::Standard`], or at once with reduced
/// motion: that scroll alone, never one round it. A header in view stays where it is.
///
/// [`Duration::Medium`]: crate::tokens::Duration::Medium
/// [`Easing::Standard`]: crate::tokens::Easing::Standard
pub fn bring_back<M: Send + 'static>(id: Id, motion: Motion) -> Task<M> {
    iced::advanced::widget::operate::<()>(Find::new(id, motion)).discard()
}

/// A scroll the header is in: which one in the tree's order, its box and how far it is scrolled.
#[derive(Debug, Clone, Copy)]
struct View {
    order: usize,
    bounds: Rectangle,
    translation: Vector,
}

/// Finds the header, and the scroll nearest round it.
struct Find {
    id: Id,
    motion: Motion,
    seen: usize,
    /// A scroll whose own children are walked next.
    entering: Option<View>,
    around: Option<View>,
    found: Option<(View, f32)>,
}

impl Find {
    fn new(id: Id, motion: Motion) -> Find {
        Find {
            id,
            motion,
            seen: 0,
            entering: None,
            around: None,
            found: None,
        }
    }
}

impl<T: Send + 'static> Operation<T> for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        let outer = self.around;
        if let Some(view) = self.entering.take() {
            self.around = Some(view);
        }
        operate(self);
        self.around = outer;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entering = Some(View {
            order: self.seen,
            bounds,
            translation,
        });
        self.seen += 1;
    }

    fn container(&mut self, id: Option<&Id>, header: Rectangle) {
        if id != Some(&self.id) {
            return;
        }
        if let Some(view) = self.around {
            let top = header.y - view.translation.y - view.bounds.y;
            let past = top + header.height - view.bounds.height;
            let by = if top < 0.0 { top } else { past.max(0.0) };
            if by.abs() > f32::EPSILON {
                self.found = Some((view, by));
            }
        }
    }

    fn finish(&self) -> Outcome<T> {
        match self.found {
            Some((view, by)) => Outcome::Chain(Box::new(Scroll {
                order: view.order,
                glide: Some(Glide {
                    by,
                    motion: self.motion,
                }),
                seen: 0,
            })),
            None => Outcome::None,
        }
    }
}

/// Sends the scroll [`Find`] found gliding: each says it may be sent just before it is walked.
struct Scroll {
    order: usize,
    glide: Option<Glide>,
    seen: usize,
}

impl<T> Operation<T> for Scroll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if self.seen == self.order
            && let Some(sent) = state.downcast_mut::<Option<Glide>>()
        {
            *sent = self.glide.take();
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        _translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.seen += 1;
    }
}

#[cfg(test)]
mod tests;
