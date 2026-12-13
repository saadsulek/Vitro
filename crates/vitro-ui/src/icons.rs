use gpui::{IntoElement, Rgba, Styled, px, svg};
use vitro_core::{FileEntry, FileKind};

pub const FOLDER_LARGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 40">
  <path d="M6 5 H17.2 C18.5 5 19.6 5.6 20.4 6.6 L22.2 9 C22.8 9.8 23.7 10.2 24.7 10.2 H42 C44.2 10.2 46 12 46 14.2 V31 C46 33.2 44.2 35 42 35 H6 C3.8 35 2 33.2 2 31 V9 C2 6.8 3.8 5 6 5 Z" fill="black" fill-opacity="0.58"/>
  <rect x="2" y="12.5" width="44" height="22.5" rx="4.2" ry="4.2" fill="black" fill-opacity="0.98"/>
</svg>"#;

pub const FOLDER_SMALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M3 6.5 C3 5.4 3.9 4.5 5 4.5 H9.4 C10.1 4.5 10.8 4.8 11.2 5.4 L12.3 6.8 C12.6 7.2 13.1 7.5 13.7 7.5 H19 C20.1 7.5 21 8.4 21 9.5 V17.5 C21 18.6 20.1 19.5 19 19.5 H5 C3.9 19.5 3 18.6 3 17.5 Z" fill="black" fill-opacity="0.58"/>
  <rect x="3" y="9" width="18" height="10.5" rx="2.2" ry="2.2" fill="black" fill-opacity="0.98"/>
</svg>"#;

pub const FILE_GENERIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M14 2.5 H6.5 C5.4 2.5 4.5 3.4 4.5 4.5 V19.5 C4.5 20.6 5.4 21.5 6.5 21.5 H17.5 C18.6 21.5 19.5 20.6 19.5 19.5 V8 Z" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M14 2.5 V8 H19.5" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_PACKAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 2.8 L20 7.2 V16.8 L12 21.2 L4 16.8 V7.2 Z" fill="black" fill-opacity="0.14" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M12 2.8 L20 7.2 L12 11.6 L4 7.2 Z" fill="black" fill-opacity="0.28"/>
  <path d="M12 11.6 V21.2 M20 7.2 L12 11.6 L4 7.2 M8 5 L16 9.4" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_MARKDOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="2.5" y="4.5" width="19" height="15" rx="2.5" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6"/>
  <path d="M6 15.5 V8.8 L9 12.2 L12 8.8 V15.5" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M16.5 8.8 V15.2 M14.3 13 L16.5 15.4 L18.7 13" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_TERMINAL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="3" y="4" width="18" height="16" rx="2.5" fill="black" fill-opacity="0.14" stroke="black" stroke-width="1.6"/>
  <path d="M3 8.2 H21" fill="none" stroke="black" stroke-width="1.3" stroke-opacity="0.5"/>
  <path d="M7 11.8 L10.2 14.3 L7 16.8" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M12.5 16.8 H17" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round"/>
</svg>"#;

pub const FILE_CODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M14 2.5 H6.5 C5.4 2.5 4.5 3.4 4.5 4.5 V19.5 C4.5 20.6 5.4 21.5 6.5 21.5 H17.5 C18.6 21.5 19.5 20.6 19.5 19.5 V8 Z" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.55" stroke-linejoin="round"/>
  <path d="M14 2.5 V8 H19.5" fill="none" stroke="black" stroke-width="1.55" stroke-linejoin="round"/>
  <path d="M9.8 11.8 L7.4 14.2 L9.8 16.6 M14.2 11.8 L16.6 14.2 L14.2 16.6 M12.7 11.2 L11.3 17.2" fill="none" stroke="black" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_CONFIG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M14 2.5 H6.5 C5.4 2.5 4.5 3.4 4.5 4.5 V19.5 C4.5 20.6 5.4 21.5 6.5 21.5 H17.5 C18.6 21.5 19.5 20.6 19.5 19.5 V8 Z" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.55" stroke-linejoin="round"/>
  <path d="M14 2.5 V8 H19.5" fill="none" stroke="black" stroke-width="1.55" stroke-linejoin="round"/>
  <path d="M10.2 11 C9.2 11 8.8 11.5 8.8 12.4 V13.2 C8.8 13.8 8.3 14.2 7.8 14.2 C8.3 14.2 8.8 14.6 8.8 15.2 V16 C8.8 16.9 9.2 17.4 10.2 17.4" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round"/>
  <path d="M13.8 11 C14.8 11 15.2 11.5 15.2 12.4 V13.2 C15.2 13.8 15.7 14.2 16.2 14.2 C15.7 14.2 15.2 14.6 15.2 15.2 V16 C15.2 16.9 14.8 17.4 13.8 17.4" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round"/>
</svg>"#;

pub const FILE_WEB: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="12" cy="12" r="8.5" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6"/>
  <ellipse cx="12" cy="12" rx="4" ry="8.5" fill="none" stroke="black" stroke-width="1.45"/>
  <path d="M3.8 9.2 H20.2 M3.8 14.8 H20.2" fill="none" stroke="black" stroke-width="1.4"/>
</svg>"#;

pub const FILE_PDF: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M14 2.5 H6.5 C5.4 2.5 4.5 3.4 4.5 4.5 V19.5 C4.5 20.6 5.4 21.5 6.5 21.5 H17.5 C18.6 21.5 19.5 20.6 19.5 19.5 V8 Z" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M14 2.5 V8 H19.5" fill="black" fill-opacity="0.28" stroke="black" stroke-width="1.5" stroke-linejoin="round"/>
  <rect x="7" y="11" width="10" height="4.2" rx="1" fill="black" fill-opacity="0.72"/>
  <path d="M7.5 18 H14.5" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round"/>
</svg>"#;

pub const FILE_DOC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M14 2.5 H6.5 C5.4 2.5 4.5 3.4 4.5 4.5 V19.5 C4.5 20.6 5.4 21.5 6.5 21.5 H17.5 C18.6 21.5 19.5 20.6 19.5 19.5 V8 Z" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M14 2.5 V8 H19.5" fill="none" stroke="black" stroke-width="1.55" stroke-linejoin="round"/>
  <path d="M8 11.2 H15.5 M8 14.5 H16 M8 17.8 H13" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round"/>
</svg>"#;

pub const FILE_TEXT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="4.5" y="3" width="15" height="18" rx="2.2" fill="black" fill-opacity="0.1" stroke="black" stroke-width="1.55"/>
  <path d="M8 8 H16 M8 11.5 H16 M8 15 H14" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round"/>
</svg>"#;

pub const FILE_SPREADSHEET: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="3.5" y="3.5" width="17" height="17" rx="2.2" fill="black" fill-opacity="0.1" stroke="black" stroke-width="1.6"/>
  <rect x="3.5" y="3.5" width="17" height="4.8" rx="1.5" fill="black" fill-opacity="0.32"/>
  <path d="M3.5 8.5 H20.5 M3.5 14 H20.5 M9.5 8.5 V20.5 M15 8.5 V20.5" fill="none" stroke="black" stroke-width="1.4"/>
</svg>"#;

pub const FILE_IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="3" y="4" width="18" height="16" rx="2.5" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <circle cx="8.5" cy="9.2" r="1.6" fill="black"/>
  <path d="M4 18.2 L9.5 13 L13 16 L16.2 12.2 L20.5 17.5 V18.5 C20.5 19.3 19.8 20 19 20 H5 C4.2 20 4 19.2 4 18.2 Z" fill="black" fill-opacity="0.55"/>
</svg>"#;

pub const FILE_VIDEO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="2.8" y="4.5" width="18.4" height="15" rx="2.5" fill="black" fill-opacity="0.14" stroke="black" stroke-width="1.6"/>
  <path d="M6.5 4.5 V19.5 M17.5 4.5 V19.5 M2.8 9.5 H6.5 M2.8 14.5 H6.5 M17.5 9.5 H21.2 M17.5 14.5 H21.2" fill="none" stroke="black" stroke-width="1.35" stroke-opacity="0.65"/>
  <path d="M10.2 9.2 L15 12 L10.2 14.8 Z" fill="black"/>
</svg>"#;

pub const FILE_AUDIO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M9.5 17.5 V6.2 L19 4.5 V15.8" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M9.5 9.5 L19 7.8" fill="none" stroke="black" stroke-width="1.5"/>
  <circle cx="7.2" cy="17.5" r="2.4" fill="black"/>
  <circle cx="16.7" cy="15.8" r="2.4" fill="black"/>
</svg>"#;

pub const FILE_3D: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 2.8 L20 7.4 L12 12 L4 7.4 Z" fill="black" fill-opacity="0.34"/>
  <path d="M12 12 L20 7.4 V16.6 L12 21.2 Z" fill="black" fill-opacity="0.14"/>
  <path d="M12 2.8 L20 7.4 V16.6 L12 21.2 L4 16.6 V7.4 Z M12 21.2 V12 M20 7.4 L12 12 L4 7.4" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_ARCHIVE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="4" y="3.5" width="16" height="17" rx="2.3" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6"/>
  <path d="M12 3.5 V12.5" fill="none" stroke="black" stroke-width="2" stroke-dasharray="2 2"/>
  <rect x="9.5" y="12.5" width="5" height="4.2" rx="1" fill="black" fill-opacity="0.8"/>
</svg>"#;

pub const FILE_DECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="3" y="4" width="18" height="12" rx="2" fill="black" fill-opacity="0.12" stroke="black" stroke-width="1.6"/>
  <path d="M12 16 V20 M8.5 20 H15.5" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round"/>
  <path d="M8.5 13 V10.5 M12 13 V8 M15.5 13 V9.5" fill="none" stroke="black" stroke-width="1.9" stroke-linecap="round"/>
</svg>"#;

pub const FILE_DATABASE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <ellipse cx="12" cy="6.2" rx="7" ry="2.7" fill="black" fill-opacity="0.28" stroke="black" stroke-width="1.55"/>
  <path d="M5 6.2 V17.8 C5 19.3 8.1 20.5 12 20.5 C15.9 20.5 19 19.3 19 17.8 V6.2" fill="black" fill-opacity="0.1" stroke="black" stroke-width="1.55"/>
  <path d="M5 12 C5 13.5 8.1 14.7 12 14.7 C15.9 14.7 19 13.5 19 12" fill="none" stroke="black" stroke-width="1.45"/>
</svg>"#;

pub const FILE_FONT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="4" y="3.5" width="16" height="17" rx="2.2" fill="black" fill-opacity="0.1" stroke="black" stroke-width="1.55"/>
  <path d="M8.5 16.5 L12 7.5 L15.5 16.5 M9.7 13.8 H14.3" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const FILE_KEY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="8.5" cy="12" r="4.2" fill="black" fill-opacity="0.16" stroke="black" stroke-width="1.65"/>
  <path d="M12.7 12 H20.5 M17.5 12 V15.2 M20.5 12 V14.5" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round"/>
</svg>"#;

// Chrome & sidebar icons
pub const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3.5 10.5 L12 3.5 L20.5 10.5"/>
  <path d="M6 9.5 V19 C6 19.8 6.7 20.5 7.5 20.5 H16.5 C17.3 20.5 18 19.8 18 19 V9.5"/>
</svg>"#;

pub const DESKTOP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="4" width="18" height="12.5" rx="2"/>
  <path d="M8.5 20 H15.5 M12 16.5 V20"/>
</svg>"#;

pub const DOWNLOADS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4 V15"/>
  <path d="M7.5 10.5 L12 15 L16.5 10.5"/>
  <path d="M4.5 17.5 V18.5 C4.5 19.6 5.4 20.5 6.5 20.5 H17.5 C18.6 20.5 19.5 19.6 19.5 18.5 V17.5"/>
</svg>"#;

pub const DRIVE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3.5" y="5" width="17" height="14" rx="2.5"/>
  <path d="M3.5 14 H20.5"/>
  <circle cx="16.5" cy="16.5" r="1" fill="black" stroke="none"/>
</svg>"#;

pub const CLOUD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7.5 18.5 H17 C19.2 18.5 21 16.8 21 14.7 C21 12.8 19.6 11.2 17.7 10.9 C17.1 7.8 14.4 5.5 11.2 5.5 C7.8 5.5 5 8.1 4.8 11.4 C3.7 12 3 13.2 3 14.5 C3 16.7 5 18.5 7.5 18.5 Z"/>
</svg>"#;

pub const PIN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 4.5 H18 V20 L12 16.2 L6 20 Z"/>
</svg>"#;

pub const SIDEBAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="4.5" width="18" height="15" rx="2.2"/>
  <path d="M9 4.5 V19.5"/>
</svg>"#;

pub const INSPECTOR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="4.5" width="18" height="15" rx="2.2"/>
  <path d="M15 4.5 V19.5"/>
</svg>"#;

pub const CHEVRON_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
  <path d="M15 5.5 L8.5 12 L15 18.5"/>
</svg>"#;

pub const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 5.5 L15.5 12 L9 18.5"/>
</svg>"#;

pub const ARROW_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 18.5 V5.5"/>
  <path d="M6.5 11 L12 5.5 L17.5 11"/>
</svg>"#;

pub const ARROW_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 5.5 V18.5"/>
  <path d="M6.5 13 L12 18.5 L17.5 13"/>
</svg>"#;

pub const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="10.5" cy="10.5" r="6.5"/>
  <path d="M15.5 15.5 L20 20"/>
</svg>"#;

pub const PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.85" stroke-linecap="round">
  <path d="M12 5 V19 M5 12 H19"/>
</svg>"#;

pub const CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.85" stroke-linecap="round">
  <path d="M6.5 6.5 L17.5 17.5 M17.5 6.5 L6.5 17.5"/>
</svg>"#;

pub const SUN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round">
  <circle cx="12" cy="12" r="4"/>
  <path d="M12 3 V5 M12 19 V21 M4.2 12 H6.2 M17.8 12 H19.8 M5.6 5.6 L7.1 7.1 M16.9 16.9 L18.4 18.4 M18.4 5.6 L16.9 7.1 M7.1 16.9 L5.6 18.4"/>
</svg>"#;

pub const MOON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 14.5 A7.5 7.5 0 1 1 9.5 4 A6 6 0 0 0 20 14.5 Z"/>
</svg>"#;

pub const EYE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2.5 12 C5 7.5 8.2 5.5 12 5.5 C15.8 5.5 19 7.5 21.5 12 C19 16.5 15.8 18.5 12 18.5 C8.2 18.5 5 16.5 2.5 12 Z"/>
  <circle cx="12" cy="12" r="2.6"/>
</svg>"#;

pub const SHARE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 15 V4"/>
  <path d="M8 8 L12 4 L16 8"/>
  <path d="M5 13.5 V18.5 C5 19.6 5.9 20.5 7 20.5 H17 C18.1 20.5 19 19.6 19 18.5 V13.5"/>
</svg>"#;

pub const HEART: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 20 C12 20 4 14.8 4 9.2 C4 6.5 6.1 4.5 8.6 4.5 C10.1 4.5 11.4 5.3 12 6.5 C12.6 5.3 13.9 4.5 15.4 4.5 C17.9 4.5 20 6.5 20 9.2 C20 14.8 12 20 12 20 Z"/>
</svg>"#;

pub const HEART_FILLED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 20.3 C12 20.3 3.7 14.9 3.7 9.2 C3.7 6.3 5.9 4.2 8.6 4.2 C10.2 4.2 11.4 5 12 6.2 C12.6 5 13.8 4.2 15.4 4.2 C18.1 4.2 20.3 6.3 20.3 9.2 C20.3 14.9 12 20.3 12 20.3 Z" fill="black"/>
</svg>"#;

pub const MORE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="5.5" cy="12" r="1.6" fill="black"/>
  <circle cx="12" cy="12" r="1.6" fill="black"/>
  <circle cx="18.5" cy="12" r="1.6" fill="black"/>
</svg>"#;

pub const VIEW_GRID: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linejoin="round">
  <rect x="4" y="4" width="6.5" height="6.5" rx="1.4"/>
  <rect x="13.5" y="4" width="6.5" height="6.5" rx="1.4"/>
  <rect x="4" y="13.5" width="6.5" height="6.5" rx="1.4"/>
  <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.4"/>
</svg>"#;

pub const VIEW_LIST: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round">
  <path d="M5 7 H19 M5 12 H19 M5 17 H19"/>
</svg>"#;

pub const VIEW_COLUMNS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3.5" y="4.5" width="17" height="15" rx="2"/>
  <path d="M9.5 4.5 V19.5 M14.5 4.5 V19.5"/>
</svg>"#;

pub const VIEW_GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3.5" y="4" width="17" height="11" rx="2"/>
  <path d="M5 19 H8 M10.5 19 H13.5 M16 19 H19"/>
</svg>"#;

pub const FOLDER_PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7 C3 5.9 3.9 5 5 5 H9.4 L11.4 7.5 H19 C20.1 7.5 21 8.4 21 9.5 V17.5 C21 18.6 20.1 19.5 19 19.5 H5 C3.9 19.5 3 18.6 3 17.5 Z"/>
  <path d="M12 11 V16 M9.5 13.5 H14.5"/>
</svg>"#;

pub const SLIDERS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round">
  <path d="M4 7 H20 M7 12 H17 M10 17 H14"/>
</svg>"#;

pub const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="3"/>
  <path d="M19.4 15 a1.65 1.65 0 0 0 .33 1.82 l.06 .06 a2 2 0 1 1 -2.83 2.83 l-.06 -.06 a1.65 1.65 0 0 0 -1.82 -.33 a1.65 1.65 0 0 0 -1 1.51 V21 a2 2 0 1 1 -4 0 v-.09 a1.65 1.65 0 0 0 -1.08 -1.51 a1.65 1.65 0 0 0 -1.82 .33 l-.06 .06 a2 2 0 1 1 -2.83 -2.83 l.06 -.06 a1.65 1.65 0 0 0 .33 -1.82 a1.65 1.65 0 0 0 -1.51 -1 H3 a2 2 0 1 1 0 -4 h.09 a1.65 1.65 0 0 0 1.51 -1.08 a1.65 1.65 0 0 0 -.33 -1.82 l-.06 -.06 a2 2 0 1 1 2.83 -2.83 l.06 .06 a1.65 1.65 0 0 0 1.82 .33 h.08 a1.65 1.65 0 0 0 1 -1.51 V3 a2 2 0 1 1 4 0 v.09 a1.65 1.65 0 0 0 1 1.51 a1.65 1.65 0 0 0 1.82 -.33 l.06 -.06 a2 2 0 1 1 2.83 2.83 l-.06 .06 a1.65 1.65 0 0 0 -.33 1.82 v.08 a1.65 1.65 0 0 0 1.51 1 H21 a2 2 0 1 1 0 4 h-.09 a1.65 1.65 0 0 0 -1.51 1 Z"/>
</svg>"#;

pub const COPY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="9" y="9" width="11" height="11" rx="2"/>
  <path d="M5 15 H4.5 C3.7 15 3 14.3 3 13.5 V4.5 C3 3.7 3.7 3 4.5 3 H13.5 C14.3 3 15 3.7 15 4.5 V5"/>
</svg>"#;

pub const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 12.5 L9.8 17.2 L19 7.5"/>
</svg>"#;

// Curated minimalist custom folder icon presets
pub const PRESET_STAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 3.2 L14.7 8.8 L20.8 9.6 L16.4 13.9 L17.5 20 L12 17 L6.5 20 L7.6 13.9 L3.2 9.6 L9.3 8.8 Z" fill="black" fill-opacity="0.22" stroke="black" stroke-width="1.65" stroke-linejoin="round"/>
</svg>"#;

pub const PRESET_BRIEFCASE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="3" y="7.5" width="18" height="12.5" rx="2.3" fill="black" fill-opacity="0.18" stroke="black" stroke-width="1.65"/>
  <path d="M8.5 7.5 V5.5 C8.5 4.4 9.4 3.5 10.5 3.5 H13.5 C14.6 3.5 15.5 4.4 15.5 5.5 V7.5 M3 12.8 H21" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round"/>
</svg>"#;

pub const PRESET_BOOK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M4.5 4.5 H11 C12 4.5 12 5.3 12 6 V19.5 C12 18.7 11.2 18 10.2 18 H4.5 Z" fill="black" fill-opacity="0.16" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M19.5 4.5 H13 C12 4.5 12 5.3 12 6 V19.5 C12 18.7 12.8 18 13.8 18 H19.5 Z" fill="black" fill-opacity="0.24" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
</svg>"#;

pub const PRESET_DESIGN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 3.2 L19.5 13.5 L15.5 20.2 H8.5 L4.5 13.5 Z" fill="black" fill-opacity="0.18" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M12 3.2 V12.5" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round"/>
  <circle cx="12" cy="13.5" r="1.8" fill="black"/>
</svg>"#;

pub const PRESET_ROCKET: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 3 C15.8 5.4 17.4 9.5 16.5 14.5 L12 18 L7.5 14.5 C6.6 9.5 8.2 5.4 12 3 Z" fill="black" fill-opacity="0.2" stroke="black" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M7.5 13.5 L4.5 16.5 L7.5 17.5 M16.5 13.5 L19.5 16.5 L16.5 17.5 M12 18 V21" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="12" cy="9.5" r="1.6" fill="black"/>
</svg>"#;

pub const PRESET_LOCK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="5" y="10.5" width="14" height="10" rx="2.3" fill="black" fill-opacity="0.22" stroke="black" stroke-width="1.65"/>
  <path d="M8.2 10.5 V7.5 C8.2 5.3 9.9 3.8 12 3.8 C14.1 3.8 15.8 5.3 15.8 7.5 V10.5" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round"/>
  <circle cx="12" cy="15.5" r="1.4" fill="black"/>
</svg>"#;

pub const PRESET_GAME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="2.8" y="6.8" width="18.4" height="10.8" rx="4.2" fill="black" fill-opacity="0.18" stroke="black" stroke-width="1.65"/>
  <path d="M7.8 10.2 V14.2 M5.8 12.2 H9.8" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round"/>
  <circle cx="15.6" cy="11.1" r="1.1" fill="black"/>
  <circle cx="17.8" cy="13.3" r="1.1" fill="black"/>
</svg>"#;

pub struct FolderIconPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub bytes: &'static [u8],
}

pub const FOLDER_PRESETS: &[FolderIconPreset] = &[
    FolderIconPreset { id: "code", label: "Code", bytes: FILE_CODE },
    FolderIconPreset { id: "terminal", label: "Scripts", bytes: FILE_TERMINAL },
    FolderIconPreset { id: "design", label: "Design", bytes: PRESET_DESIGN },
    FolderIconPreset { id: "photos", label: "Photos", bytes: FILE_IMAGE },
    FolderIconPreset { id: "video", label: "Video", bytes: FILE_VIDEO },
    FolderIconPreset { id: "music", label: "Music", bytes: FILE_AUDIO },
    FolderIconPreset { id: "3d", label: "3D", bytes: FILE_3D },
    FolderIconPreset { id: "book", label: "Docs", bytes: PRESET_BOOK },
    FolderIconPreset { id: "work", label: "Work", bytes: PRESET_BRIEFCASE },
    FolderIconPreset { id: "rocket", label: "Launch", bytes: PRESET_ROCKET },
    FolderIconPreset { id: "star", label: "Starred", bytes: PRESET_STAR },
    FolderIconPreset { id: "heart", label: "Loved", bytes: HEART_FILLED },
    FolderIconPreset { id: "lock", label: "Private", bytes: PRESET_LOCK },
    FolderIconPreset { id: "cloud", label: "Cloud", bytes: CLOUD },
    FolderIconPreset { id: "archive", label: "Archive", bytes: FILE_ARCHIVE },
    FolderIconPreset { id: "game", label: "Games", bytes: PRESET_GAME },
];

pub fn preset_icon_bytes(id: &str) -> Option<&'static [u8]> {
    FOLDER_PRESETS.iter().find(|p| p.id == id).map(|p| p.bytes)
}

pub fn preset_label(id: &str) -> &'static str {
    FOLDER_PRESETS
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.label)
        .unwrap_or("Custom")
}

pub fn icon(bytes: &'static [u8], size_px: f32, color: Rgba) -> impl IntoElement {
    svg()
        .data(bytes)
        .flex_shrink_0()
        .size(px(size_px))
        .text_color(color)
}

pub fn folder_icon_large(width_px: f32, height_px: f32, color: Rgba) -> impl IntoElement {
    svg()
        .data(FOLDER_LARGE)
        .flex_shrink_0()
        .w(px(width_px))
        .h(px(height_px))
        .text_color(color)
}

pub fn is_package_entry(entry: &FileEntry) -> bool {
    matches!(
        entry.extension.as_str(),
        "app" | "xcodeproj" | "xcworkspace" | "pkg" | "bundle" | "framework" | "playground" | "kext"
    )
}

/// Select the most specific vector file icon based on extension, bundle type, and `FileKind`.
pub fn entry_icon_bytes(entry: &FileEntry) -> &'static [u8] {
    let ext = entry.extension.as_str();
    if is_package_entry(entry) {
        return FILE_PACKAGE;
    }
    if entry.is_dir {
        return FOLDER_SMALL;
    }

    match ext {
        // Markdown
        "md" | "markdown" | "mdx" => FILE_MARKDOWN,
        // Shell / terminal scripts
        "sh" | "zsh" | "bash" | "fish" | "command" | "bat" | "ps1" => FILE_TERMINAL,
        // Structured config / data
        "json" | "yaml" | "yml" | "toml" | "xml" | "plist" | "ini" | "env" | "lock"
        | "xcconfig" | "entitlements" | "storekit" => FILE_CONFIG,
        // Web markup & styles
        "html" | "htm" | "css" | "scss" | "less" => FILE_WEB,
        // Spreadsheets & tabular data
        "csv" | "tsv" | "xlsx" | "xls" | "numbers" => FILE_SPREADSHEET,
        // Databases & SQL
        "sqlite" | "sqlite3" | "db" | "sql" => FILE_DATABASE,
        // Plain text & logs
        "txt" | "log" => FILE_TEXT,
        // Fonts
        "ttf" | "otf" | "woff" | "woff2" => FILE_FONT,
        // Keys & certificates
        "pem" | "crt" | "cer" | "pub" | "p12" | "mobileprovision" => FILE_KEY,
        // Fallback to high-level FileKind
        _ => match entry.kind {
            FileKind::Folder => FOLDER_SMALL,
            FileKind::Image => FILE_IMAGE,
            FileKind::Pdf => FILE_PDF,
            FileKind::Document => FILE_DOC,
            FileKind::Markdown => FILE_MARKDOWN,
            FileKind::Code => FILE_CODE,
            FileKind::Model3D => FILE_3D,
            FileKind::Video => FILE_VIDEO,
            FileKind::Audio => FILE_AUDIO,
            FileKind::Archive => FILE_ARCHIVE,
            FileKind::Presentation => FILE_DECK,
            FileKind::Other => {
                let low = entry.name.to_ascii_lowercase();
                if matches!(low.as_str(), "makefile" | "dockerfile" | "podfile" | "gemfile") {
                    FILE_TERMINAL
                } else if matches!(low.as_str(), "license" | "readme" | "changelog") {
                    FILE_TEXT
                } else {
                    FILE_GENERIC
                }
            }
        },
    }
}

/// Human-friendly type label for List view & Quick View.
pub fn entry_type_label(entry: &FileEntry) -> &'static str {
    match entry.extension.as_str() {
        "app" => "Application",
        "xcodeproj" => "Xcode Project",
        "xcworkspace" => "Workspace",
        "pkg" => "Package",
        "sh" | "zsh" | "bash" | "fish" | "command" => "Shell Script",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "plist" => "Property List",
        "csv" | "tsv" | "xlsx" | "xls" | "numbers" => "Spreadsheet",
        "sqlite" | "sqlite3" | "db" | "sql" => "Database",
        "swift" => "Swift",
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" => "JavaScript",
        "py" => "Python",
        "html" | "htm" => "HTML",
        "css" | "scss" => "Stylesheet",
        "txt" => "Plain Text",
        "log" => "Log File",
        "ttf" | "otf" | "woff" | "woff2" => "Font",
        _ => entry.kind.display_name(),
    }
}

pub fn entry_icon(entry: &FileEntry, size_px: f32, color: Rgba) -> impl IntoElement {
    icon(entry_icon_bytes(entry), size_px, color)
}

pub fn sidebar_place_icon(icon_key: &str, size_px: f32, color: Rgba) -> impl IntoElement {
    let bytes = match icon_key {
        "home" | "clock" => HOME,
        "desktop" => DESKTOP,
        "download" => DOWNLOADS,
        "document" => FILE_DOC,
        _ => FOLDER_SMALL,
    };
    icon(bytes, size_px, color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn all_svg_icons_parse_and_rasterize_cleanly() {
        let renderer = gpui::SvgRenderer::new(Arc::new(()));
        let all: &[(&str, &[u8])] = &[
            ("FOLDER_LARGE", FOLDER_LARGE),
            ("FOLDER_SMALL", FOLDER_SMALL),
            ("FILE_GENERIC", FILE_GENERIC),
            ("FILE_PACKAGE", FILE_PACKAGE),
            ("FILE_MARKDOWN", FILE_MARKDOWN),
            ("FILE_TERMINAL", FILE_TERMINAL),
            ("FILE_CODE", FILE_CODE),
            ("FILE_CONFIG", FILE_CONFIG),
            ("FILE_WEB", FILE_WEB),
            ("FILE_PDF", FILE_PDF),
            ("FILE_DOC", FILE_DOC),
            ("FILE_TEXT", FILE_TEXT),
            ("FILE_SPREADSHEET", FILE_SPREADSHEET),
            ("FILE_IMAGE", FILE_IMAGE),
            ("FILE_VIDEO", FILE_VIDEO),
            ("FILE_AUDIO", FILE_AUDIO),
            ("FILE_3D", FILE_3D),
            ("FILE_ARCHIVE", FILE_ARCHIVE),
            ("FILE_DECK", FILE_DECK),
            ("FILE_DATABASE", FILE_DATABASE),
            ("FILE_FONT", FILE_FONT),
            ("FILE_KEY", FILE_KEY),
            ("HOME", HOME),
            ("DESKTOP", DESKTOP),
            ("DOWNLOADS", DOWNLOADS),
            ("DRIVE", DRIVE),
            ("CLOUD", CLOUD),
            ("PIN", PIN),
            ("SIDEBAR", SIDEBAR),
            ("INSPECTOR", INSPECTOR),
            ("CHEVRON_LEFT", CHEVRON_LEFT),
            ("CHEVRON_RIGHT", CHEVRON_RIGHT),
            ("ARROW_UP", ARROW_UP),
            ("ARROW_DOWN", ARROW_DOWN),
            ("SEARCH", SEARCH),
            ("PLUS", PLUS),
            ("CLOSE", CLOSE),
            ("SUN", SUN),
            ("MOON", MOON),
            ("EYE", EYE),
            ("SHARE", SHARE),
            ("HEART", HEART),
            ("HEART_FILLED", HEART_FILLED),
            ("MORE", MORE),
            ("VIEW_GRID", VIEW_GRID),
            ("VIEW_LIST", VIEW_LIST),
            ("VIEW_COLUMNS", VIEW_COLUMNS),
            ("VIEW_GALLERY", VIEW_GALLERY),
            ("FOLDER_PLUS", FOLDER_PLUS),
            ("SLIDERS", SLIDERS),
            ("SETTINGS", SETTINGS),
            ("COPY", COPY),
            ("CHECK", CHECK),
            ("PRESET_STAR", PRESET_STAR),
            ("PRESET_BRIEFCASE", PRESET_BRIEFCASE),
            ("PRESET_BOOK", PRESET_BOOK),
            ("PRESET_DESIGN", PRESET_DESIGN),
            ("PRESET_ROCKET", PRESET_ROCKET),
            ("PRESET_LOCK", PRESET_LOCK),
            ("PRESET_GAME", PRESET_GAME),
        ];

        for &(name, bytes) in all {
            let img = renderer
                .render_single_frame(bytes, 2.0)
                .unwrap_or_else(|e| panic!("SVG icon {name} failed to render: {e}"));
            let sz = img.size(0);
            assert!(
                sz.width.0 > 0 && sz.height.0 > 0,
                "SVG icon {name} rendered empty size"
            );
        }
    }
}
