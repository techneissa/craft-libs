//! Menu presets with `MenuItem` rows, menu-bar keys and mnemonics.

mod alternate;
pub mod bar;
pub(crate) mod edit;
pub(crate) mod icon_row;
pub(crate) mod item;
#[doc(hidden)]
pub mod level;
pub(crate) mod panel;
pub(crate) mod popup;
pub mod search;
#[cfg(feature = "suite")]
pub(crate) mod stories;
mod words;

pub use alternate::Alternate;
pub use bar::{MenuBar, MenuBarOutput, MenuBarStyle, MenuHelp, MenuTitle, MenuTitleLook, MenuTitlePad};
pub(crate) use edit::text_menu;
pub use edit::{EditMenu, EditMenuOutput};
pub use icon_row::{MenuIcon, MenuIconRow, MenuIconRowOutput};
pub use item::{MenuItem, MenuItemOutput, MenuItemStyle, MenuShortcut};
pub use level::ValueMark;
pub use panel::{GroupItem, PanelMenu, PanelMenuOutput, PanelRow};
#[doc(hidden)]
pub use popup::entry_rows;
#[doc(hidden)]
pub use popup::layer;
pub(crate) use popup::pick_values_from;
pub use popup::{
    Menu, MenuOutput, MenuPick, MenuRow, MenuStep, MenuStyle, context_row_action, menu_rows, put_row_action, row_action_label, set_row_action_label,
    take_row_action,
};
pub use search::{HelpEntry, SearchIndex, SearchWords, Synonyms, rank};
pub use words::MenuWords;
