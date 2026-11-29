//! The core of fmc: pure logic with no I/O and no `opentui`.
//! The binary (`main.rs`) adds the services, the app loop, and the views on top.

pub mod bulk;
pub mod diff;
pub mod explorer;
pub mod find;
pub mod keys;
pub mod layout;
pub mod line_edit;
pub mod lines;
pub mod overlay;
pub mod picker;
pub mod reader;
pub mod settings;
pub mod state;
pub mod text;
pub mod theme;
pub mod visits;
