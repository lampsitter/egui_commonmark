//! Shared code for egui_commonmark and egui_commonmark_macro. Breaking changes will happen and
//! should ideally not be relied upon. Only items that can been seen in this documentation
//! can be safely used directly.

#[doc(hidden)]
pub mod alerts;
#[doc(hidden)]
pub mod elements;
#[doc(hidden)]
pub mod misc;
#[doc(hidden)]
pub mod pulldown;
#[doc(hidden)]
pub mod search;

#[cfg(feature = "embedded_image")]
mod data_url_loader;

// For ease of use in proc macros
#[doc(hidden)]
pub use {
    alerts::{Alert, AlertBundle, alert_ui},
    // Pretty much every single element in this module is used by the proc macros
    elements::*,
    misc::{CodeBlock, CommonMarkOptions, Image, Link, prepare_show},
};

// The only structs that may be used directly. (If one does not need egui_commonmark)
pub use misc::CommonMarkCache;
#[cfg(feature = "regex")]
pub use misc::SearchOptions;

#[cfg(feature = "better_syntax_highlighting")]
pub use syntect;

/// Takes [`egui::Ui`], the math text to be rendered and whether it is inline
pub type RenderMathFn = dyn Fn(&mut egui::Ui, &str, bool);
/// Takes [`egui::Ui`] and the html text to be rendered/used
pub type RenderHtmlFn = dyn Fn(&mut egui::Ui, &str);
/// Takes [`egui::Ui`] and the code block text to be rendered/used
pub type RenderCodeBlockFn = dyn Fn(&mut egui::Ui, String);
