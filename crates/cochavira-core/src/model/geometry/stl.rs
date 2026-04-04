//! STL geometry loader and voxelizer
//!
//! Responsabilidad:
//! - Cargar archivos STL (binary y ASCII)
//! - Construir BVH (Bounding Volume Hierarchy) para aceleración
//! - Voxelizar geometría a malla FDTD
//! - Asignar materiales por voxel

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Triangle in 3D space
#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub v0: [f32; 3],
    pub v1: [f32; 3],
    pub v2: [f32; 3],
    pub normal: [f32; 3],
}

impl Triangle {
    /// Calculate centroid of triangle
    pub fn centroid(&self) -> [f32; 3] {
        [
            (self.v0[0] + self.v1[0] + self.v2[0]) / 3.0,
            (self.v0[1] + self.v1[1] + self.v2[1]) / 3.0,
            (self.v0[2] + self.v1[2] + self.v2[2]) / 3.0,
        ]
    }

    /// Calculate bounding box of triangle
    pub fn bbox(&self) -> ([f32; 3], [f32; 3]) {
        let min = [
            self.v0[0]
                .min(self.v1[0])
                .min(self.v2[0]),
            self.v0[1]
                .min(self.v1[1])
                .min(self.v2[1]),
            self.v0[2]
                .min(self.v1[2])
                .min(self.v2[2]),
        ];
        let max = [
            self.v0[0]
                .max(self.v1[0])
                .max(self.v2[0]),
            self.v0[1]
                .max(self.v1[1])
                .max(self.v2[1]),
            self.v0[2]
                .max(self.v1[2])
                .max(self.v2[2]),
        ];
        (min, max)
    }
}

/// Axis-Aligned Bounding Box
#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl Aabb {
    pub fn new(min: [f32; 3], max: [f32; 3]) -> Self {
        Self { min, max }
    }

    /// Check if point is inside AABB
    pub fn contains_point(&self, point: [f32; 3]) -> bool {
        point[0] >= self.min[0]
            && point[0] <= self.max[0]
            && point[1] >= self.min[1]
            && point[1] <= self.max[1]
            && point[2] >= self.min[2]
            && point[2] <= self.max[2]
    }

    /// Calculate volume
    pub fn volume(&self) -> f32 {
        let dx = self.max[0] - self.min[0];
        let dy = self.max[1] - self.min[1];
        let dz = self.max[2] - self.min[2];
        dx * dy * dz
    }

    /// Merge two AABBs
    pub fn merge(&self, other: &Aabb) -> Aabb {
        Aabb {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }
}

/// BVH node for accelerating ray-triangle intersection
#[derive(Debug, Clone)]
pub struct BVHNode {
    pub bbox: Aabb,
    pub left: Option<Box<BVHNode>>,
    pub right: Option<Box<BVHNode>>,
    pub triangles: Vec<usize>, // Indices into triangle array
}

impl BVHNode {
    pub fn is_leaf(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }
}

/// STL mesh with BVH acceleration structure
#[derive(Debug, Clone)]
pub struct STLMesh {
    pub triangles: Vec<Triangle>,
    pub bvh: BVHNode,
    pub name: String,
}

impl STLMesh {
    /// Load STL from file (binary or ASCII)
    pub fn from_file(path: &Path, name: &str) -> Result<Self, String> {
        let content = std::fs::read(path).map_err(|e| format!("Failed to read file: {}", e))?;
        
        // Try binary STL first (faster)
        if let Ok(mesh) = Self::from_binary_stl(&content, name) {
            return Ok(mesh);
        }

        // Fall back to ASCII STL
        let text = std::str::from_utf8(&content)
            .map_err(|_| "File is neither valid binary nor ASCII STL".to_string())?;
        Self::from_ascii_stl(text, name)
    }

    /// Parse binary STL
    fn from_binary_stl(data: &[u8], name: &str) -> Result<Self, String> {
        if data.len() < 84 {
            return Err("Binary STL too short".to_string());
        }

        let num_triangles = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
        let expected_size = 84 + num_triangles * 50;

        if data.len() < expected_size {
            return Err("Binary STL data incomplete".to_string());
        }

        let mut triangles = Vec::with_capacity(num_triangles);

        for i in 0..num_triangles {
            let offset = 84 + i * 50;
            let nx = f32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]]);
            let ny = f32::from_le_bytes([data[offset + 4], data[offset + 5], data[offset + 6], data[offset + 7]]);
            let nz = f32::from_le_bytes([data[offset + 8], data[offset + 9], data[offset + 10], data[offset + 11]]);

            let v0x = f32::from_le_bytes([data[offset + 12], data[offset + 13], data[offset + 14], data[offset + 15]]);
            let v0y = f32::from_le_bytes([data[offset + 16], data[offset + 17], data[offset + 18], data[offset + 19]]);
            let v0z = f32::from_le_bytes([data[offset + 20], data[offset + 21], data[offset + 22], data[offset + 23]]);

            let v1x = f32::from_le_bytes([data[offset + 24], data[offset + 25], data[offset + 26], data[offset + 27]]);
            let v1y = f32::from_le_bytes([data[offset + 28], data[offset + 29], data[offset + 30], data[offset + 31]]);
            let v1z = f32::from_le_bytes([data[offset + 32], data[offset + 33], data[offset + 34], data[offset + 35]]);

            let v2x = f32::from_le_bytes([data[offset + 36], data[offset + 37], data[offset + 38], data[offset + 39]]);
            let v2y = f32::from_le_bytes([data[offset + 40], data[offset + 41], data[offset + 42], data[offset + 43]]);
            let v2z = f32::from_le_bytes([data[offset + 44], data[offset + 45], data[offset + 46], data[offset + 47]]);

            triangles.push(Triangle {
                v0: [v0x, v0y, v0z],
                v1: [v1x, v1y, v1z],
                v2: [v2x, v2y, v2z],
                normal: [nx, ny, nz],
            });
        }

        let bvh = build_bvh(&triangles, (0..triangles.len()).collect::<Vec<_>>().as_slice());

        Ok(Self {
            triangles,
            bvh,
            name: name.to_string(),
        })
    }

    /// Parse ASCII STL
    fn from_ascii_stl(text: &str, name: &str) -> Result<Self, String> {
        let mut triangles = Vec::new();
        let mut current_normal = [0.0; 3];
        let mut vertices = Vec::new();

        for line in text.lines() {
            let line = line.trim();

            if line.starts_with("facet normal") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 5 {
                    current_normal = [
                        parts[2].parse().unwrap_or(0.0),
                        parts[3].parse().unwrap_or(0.0),
                        parts[4].parse().unwrap_or(0.0),
                    ];
                }
            } else if line.starts_with("vertex") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 4 {
                    let x = parts[1].parse().unwrap_or(0.0);
                    let y = parts[2].parse().unwrap_or(0.0);
                    let z = parts[3].parse().unwrap_or(0.0);
                    vertices.push([x, y, z]);
                }
            } else if line == "endfacet" {
                if vertices.len() == 3 {
                    triangles.push(Triangle {
                        v0: vertices[0],
                        v1: vertices[1],
                        v2: vertices[2],
                        normal: current_normal,
                    });
                }
                vertices.clear();
            }
        }

        if triangles.is_empty() {
            return Err("No triangles found in STL file".to_string());
        }

        let bvh = build_bvh(&triangles, (0..triangles.len()).collect::<Vec<_>>().as_slice());

        Ok(Self {
            triangles,
            bvh,
            name: name.to_string(),
        })
    }

    /// Check if a point is inside the mesh using ray casting
    pub fn point_inside(&self, point: [f32; 3]) -> bool {
        // Cast ray in +X direction and count intersections
        let ray_origin = point;
        let ray_direction = [1.0, 0.0, 0.0];

        let intersections = self.ray_triangle_intersections(ray_origin, ray_direction);

        // Odd number of intersections means point is inside
        intersections % 2 == 1
    }

    /// Count ray-triangle intersections (optimized with BVH)
    fn ray_triangle_intersections(&self, origin: [f32; 3], direction: [f32; 3]) -> usize {
        let mut count = 0;
        self.ray_intersect_bvh(&self.bvh, origin, direction, &mut count);
        count
    }

    /// Recursively check ray intersection with BVH
    fn ray_intersect_bvh(&self, node: &BVHNode, origin: [f32; 3], direction: [f32; 3], count: &mut usize) {
        // First check if ray intersects bounding box
        if !self.ray_aabb_intersect(origin, direction, &node.bbox) {
            return;
        }

        if node.is_leaf() {
            // Check all triangles in leaf node
            for &tri_idx in &node.triangles {
                if self.ray_triangle_intersect(origin, direction, &self.triangles[tri_idx]) {
                    *count += 1;
                }
            }
        } else {
            if let Some(ref left) = node.left {
                self.ray_intersect_bvh(left, origin, direction, count);
            }
            if let Some(ref right) = node.right {
                self.ray_intersect_bvh(right, origin, direction, count);
            }
        }
    }

    /// Ray-AABB intersection test
    fn ray_aabb_intersect(&self, origin: [f32; 3], direction: [f32; 3], aabb: &Aabb) -> bool {
        let mut t_min = f32::NEG_INFINITY;
        let mut t_max = f32::INFINITY;

        for i in 0..3 {
            if direction[i].abs() < 1e-8 {
                // Ray is parallel to slab
                if origin[i] < aabb.min[i] || origin[i] > aabb.max[i] {
                    return false;
                }
            } else {
                let inv_d = 1.0 / direction[i];
                let mut t1 = (aabb.min[i] - origin[i]) * inv_d;
                let mut t2 = (aabb.max[i] - origin[i]) * inv_d;

                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }

                t_min = t_min.max(t1);
                t_max = t_max.min(t2);

                if t_min > t_max {
                    return false;
                }
            }
        }

        t_max >= 0.0
    }

    /// Ray-triangle intersection using Möller–Trumbore algorithm
    fn ray_triangle_intersect(&self, origin: [f32; 3], direction: [f32; 3], tri: &Triangle) -> bool {
        const EPSILON: f32 = 1e-8;

        let edge1 = [
            tri.v1[0] - tri.v0[0],
            tri.v1[1] - tri.v0[1],
            tri.v1[2] - tri.v0[2],
        ];
        let edge2 = [
            tri.v2[0] - tri.v0[0],
            tri.v2[1] - tri.v0[1],
            tri.v2[2] - tri.v0[2],
        ];

        let h = [
            direction[1] * edge2[2] - direction[2] * edge2[1],
            direction[2] * edge2[0] - direction[0] * edge2[2],
            direction[0] * edge2[1] - direction[1] * edge2[0],
        ];

        let a = edge1[0] * h[0] + edge1[1] * h[1] + edge1[2] * h[2];

        if a.abs() < EPSILON {
            return false; // Ray is parallel to triangle
        }

        let f = 1.0 / a;
        let s = [
            origin[0] - tri.v0[0],
            origin[1] - tri.v0[1],
            origin[2] - tri.v0[2],
        ];

        let u = f * (s[0] * h[0] + s[1] * h[1] + s[2] * h[2]);
        if !(0.0..=1.0).contains(&u) {
            return false;
        }

        let q = [
            s[1] * edge2[2] - s[2] * edge2[1],
            s[2] * edge2[0] - s[0] * edge2[2],
            s[0] * edge2[1] - s[1] * edge2[0],
        ];

        let v = f * (direction[0] * q[0] + direction[1] * q[1] + direction[2] * q[2]);
        if !(0.0..=1.0).contains(&v) || u + v > 1.0 {
            return false;
        }

        let t = f * (edge2[0] * q[0] + edge2[1] * q[1] + edge2[2] * q[2]);

        t > EPSILON
    }

    /// Get bounding box of entire mesh
    pub fn bbox(&self) -> Aabb {
        self.bvh.bbox
    }
}

/// Build BVH from triangle list
///
/// Uses simple recursive partitioning on longest axis
fn build_bvh(triangles: &[Triangle], indices: &[usize]) -> BVHNode {
    if indices.is_empty() {
        panic!("Cannot build BVH with no triangles");
    }

    // Calculate bounding box
    let mut bbox = Aabb {
        min: [f32::INFINITY; 3],
        max: [f32::NEG_INFINITY; 3],
    };

    for &idx in indices {
        let tri = &triangles[idx];
        let (tri_min, tri_max) = tri.bbox();
        bbox.min[0] = bbox.min[0].min(tri_min[0]);
        bbox.min[1] = bbox.min[1].min(tri_min[1]);
        bbox.min[2] = bbox.min[2].min(tri_min[2]);
        bbox.max[0] = bbox.max[0].max(tri_max[0]);
        bbox.max[1] = bbox.max[1].max(tri_max[1]);
        bbox.max[2] = bbox.max[2].max(tri_max[2]);
    }

    // If few triangles, make leaf node
    if indices.len() <= 4 {
        return BVHNode {
            bbox,
            left: None,
            right: None,
            triangles: indices.to_vec(),
        };
    }

    // Find longest axis
    let extent = [
        bbox.max[0] - bbox.min[0],
        bbox.max[1] - bbox.min[1],
        bbox.max[2] - bbox.min[2],
    ];

    let axis = extent
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap_or(0);

    // Sort indices by centroid along axis
    let mut sorted_indices = indices.to_vec();
    sorted_indices.sort_by(|&a, &b| {
        let ca = triangles[a].centroid()[axis];
        let cb = triangles[b].centroid()[axis];
        ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal)
    });

    // Split in half
    let mid = sorted_indices.len() / 2;
    let left_indices = &sorted_indices[..mid];
    let right_indices = &sorted_indices[mid..];

    let left = Box::new(build_bvh(triangles, left_indices));
    let right = Box::new(build_bvh(triangles, right_indices));

    BVHNode {
        bbox,
        left: Some(left),
        right: Some(right),
        triangles: Vec::new(),
    }
}

/// Voxelized grid representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoxelGrid {
    /// Grid dimensions (nx, ny, nz)
    pub dims: (usize, usize, usize),

    /// Cell size in meters (dx, dy, dz)
    pub cell_size: (f32, f32, f32),

    /// Origin of grid in world coordinates
    pub origin: [f32; 3],

    /// Material index per voxel (0 = vacuum)
    pub materials: Vec<u32>,

    /// Whether each voxel is inside geometry
    pub occupancy: Vec<bool>,
}

impl VoxelGrid {
    /// Create a new voxel grid
    pub fn new(dims: (usize, usize, usize), cell_size: (f32, f32, f32), origin: [f32; 3]) -> Self {
        let total = dims.0 * dims.1 * dims.2;
        Self {
            dims,
            cell_size,
            origin,
            materials: vec![0; total],
            occupancy: vec![false; total],
        }
    }

    /// Get linear index from 3D coordinates
    #[inline]
    pub fn index(&self, x: usize, y: usize, z: usize) -> usize {
        z * self.dims.0 * self.dims.1 + y * self.dims.0 + x
    }

    /// Convert grid coordinates to world coordinates
    pub fn grid_to_world(&self, x: usize, y: usize, z: usize) -> [f32; 3] {
        [
            self.origin[0] + (x as f32 + 0.5) * self.cell_size.0,
            self.origin[1] + (y as f32 + 0.5) * self.cell_size.1,
            self.origin[2] + (z as f32 + 0.5) * self.cell_size.2,
        ]
    }

    /// Convert world coordinates to grid coordinates
    pub fn world_to_grid(&self, x: f32, y: f32, z: f32) -> Option<(usize, usize, usize)> {
        let gx = ((x - self.origin[0]) / self.cell_size.0).floor() as isize;
        let gy = ((y - self.origin[1]) / self.cell_size.1).floor() as isize;
        let gz = ((z - self.origin[2]) / self.cell_size.2).floor() as isize;

        if gx >= 0 && gx < self.dims.0 as isize
            && gy >= 0 && gy < self.dims.1 as isize
            && gz >= 0 && gz < self.dims.2 as isize
        {
            Some((gx as usize, gy as usize, gz as usize))
        } else {
            None
        }
    }

    /// Set material for a voxel
    pub fn set_voxel(&mut self, x: usize, y: usize, z: usize, material_id: u32, occupied: bool) {
        if x < self.dims.0 && y < self.dims.1 && z < self.dims.2 {
            let idx = self.index(x, y, z);
            self.materials[idx] = material_id;
            self.occupancy[idx] = occupied;
        }
    }

    /// Get material for a voxel
    pub fn get_material(&self, x: usize, y: usize, z: usize) -> Option<u32> {
        if x < self.dims.0 && y < self.dims.1 && z < self.dims.2 {
            Some(self.materials[self.index(x, y, z)])
        } else {
            None
        }
    }
}

/// Voxelize an STL mesh into a grid
///
/// Complexity: O(N_voxels * log(N_triangles)) using BVH acceleration
pub fn voxelize_mesh(
    mesh: &STLMesh,
    dims: (usize, usize, usize),
    cell_size: (f32, f32, f32),
    origin: [f32; 3],
) -> VoxelGrid {
    let mut grid = VoxelGrid::new(dims, cell_size, origin);

    // For each voxel, check if center is inside mesh
    for z in 0..dims.2 {
        for y in 0..dims.1 {
            for x in 0..dims.0 {
                let world_pos = grid.grid_to_world(x, y, z);

                if mesh.point_inside(world_pos) {
                    grid.set_voxel(x, y, z, 1, true); // Material ID 1 for now
                }
            }
        }
    }

    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aabb_contains_point() {
        let aabb = Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert!(aabb.contains_point([0.5, 0.5, 0.5]));
        assert!(!aabb.contains_point([2.0, 0.5, 0.5]));
    }

    #[test]
    fn test_voxel_grid_indexing() {
        let grid = VoxelGrid::new((10, 10, 10), (1e-9, 1e-9, 1e-9), [0.0; 3]);
        assert_eq!(grid.index(0, 0, 0), 0);
        assert_eq!(grid.index(1, 0, 0), 1);
        assert_eq!(grid.index(0, 1, 0), 10);
        assert_eq!(grid.index(0, 0, 1), 100);
    }

    #[test]
    fn test_grid_world_conversion() {
        let grid = VoxelGrid::new((10, 10, 10), (1e-9, 1e-9, 1e-9), [0.0; 3]);
        let world = grid.grid_to_world(0, 0, 0);
        assert!((world[0] - 0.5e-9).abs() < 1e-15);

        let grid_coords = grid.world_to_grid(0.5e-9, 0.5e-9, 0.5e-9);
        assert_eq!(grid_coords, Some((0, 0, 0)));
    }
}
