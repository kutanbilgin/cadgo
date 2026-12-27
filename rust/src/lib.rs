//! CadGo CAD motoru.
//!
//! Katmanlar:
//! - `model`: formattan bağımsız çizim modeli
//! - `dxf_read` / `dxf_write`: DXF okuma-yazma
//! - `scene`: çizilebilir sahne üretimi ve ikili kodlama
//! - `edit`: düzenleme komutları, geri al / yinele
//! - `pick`: seçim (isabet testi)
//! - `props`: nesne özellikleri
//! - `view3d`: 3B tel kafes üretimi
//! - `ffi`: Flutter'a C arayüzü

pub mod colors;
pub mod curves;
pub mod dxf_read;
pub mod dxf_write;
pub mod dwg;
pub mod geom;
pub mod model;
pub mod scene;
pub mod text;
pub mod edit;
pub mod ffi;
pub mod i18n;
pub mod props;
pub mod transform;
pub mod view3d;
