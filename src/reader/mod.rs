//! Reader logic: what a document is once its bytes are read, which
//! filetypes are highlighted, and the footer's scroll position. Motions, jump history, and search follow.

pub mod alerts;
pub mod associations;
pub mod badges;
pub mod binary;
pub mod database;
pub mod document;
pub mod frontmatter;
pub mod glob;
pub mod headings;
pub mod hex;
pub mod html;
pub mod image;
pub mod images;
pub mod jump;
pub mod language;
pub mod markdown;
pub mod mermaid;
pub mod motion;
pub mod position;
pub mod rendered_search;
pub mod rendered_signs;
pub mod search;
pub mod tables;
