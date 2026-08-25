pub mod stl;
pub mod generators;
pub mod cache;
pub mod gates;

pub use stl::{STLMesh, VoxelGrid, Triangle, voxelize_mesh};
pub use generators::{box_mesh, cylinder_mesh, ring_resonator_mesh, waveguide_path_mesh, sphere_mesh, mzi_splitter_arms_mesh};
pub use cache::{GeometryCache, CacheKey};
pub use gates::{logic_gate_mesh, GateGeometryParams};
