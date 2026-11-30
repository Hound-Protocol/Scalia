//! Scalia renderer: camera maths, meshes and shaders (tested natively), and the wgpu renderer.

pub mod bend;
pub mod camera;
pub mod contact;
pub mod crawl;
pub mod mesh;
pub mod pose;
pub mod prims;
pub mod shaders;
pub mod skeleton;
pub mod skin;
pub mod sky;
pub mod ui;
pub mod gpu;

pub use wgpu::SurfaceTarget;
