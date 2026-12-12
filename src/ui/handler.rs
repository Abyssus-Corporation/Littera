use std::rc::Rc;

use gpui::{App, Window};

/// Cloneable callback for UI events that carry no data (click on a button, close, toggle...).
pub type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
