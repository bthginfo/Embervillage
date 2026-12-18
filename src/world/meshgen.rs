//! Mesh building helpers for procedural props and creatures.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

#[derive(Default, Clone)]
pub struct MeshBuf {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

impl MeshBuf {
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    /// Append a mesh with a transform; `color(local_pos, world_pos, normal)` gives linear RGBA.
    pub fn add(&mut self, mesh: &Mesh, tf: Transform, color: impl Fn(Vec3, Vec3, Vec3) -> [f32; 4]) {
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
        let n = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(n)) => n.clone(),
            _ => vec![[0.0, 1.0, 0.0]; p.len()],
        };
        let base = self.pos.len() as u32;
        let mat = tf.to_matrix();
        let nmat = mat.inverse().transpose();
        for (i, v) in p.iter().enumerate() {
            let lp = Vec3::from(*v);
            let wp = mat.transform_point3(lp);
            let wn = nmat.transform_vector3(Vec3::from(n[i])).normalize_or_zero();
            self.pos.push(wp.to_array());
            self.nrm.push(wn.to_array());
            self.col.push(color(lp, wp, wn));
        }
        match mesh.indices() {
            Some(Indices::U32(ix)) => self.idx.extend(ix.iter().map(|i| i + base)),
            Some(Indices::U16(ix)) => self.idx.extend(ix.iter().map(|i| *i as u32 + base)),
            None => self.idx.extend((0..p.len() as u32).map(|i| i + base)),
        }
    }

    pub fn add_solid(&mut self, mesh: &Mesh, tf: Transform, c: LinearRgba) {
        let arr = c.to_f32_array();
        self.add(mesh, tf, move |_, _, _| arr);
    }

    /// Raw triangle (world space) with flat normal.
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: [f32; 4]) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let base = self.pos.len() as u32;
        for v in [a, b, c] {
            self.pos.push(v.to_array());
            self.nrm.push(n.to_array());
            self.col.push(col);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }

    pub fn append(&mut self, other: &MeshBuf) {
        let base = self.pos.len() as u32;
        self.pos.extend_from_slice(&other.pos);
        self.nrm.extend_from_slice(&other.nrm);
        self.col.extend_from_slice(&other.col);
        self.idx.extend(other.idx.iter().map(|i| i + base));
    }

    pub fn translated(&self, offset: Vec3) -> MeshBuf {
        let mut m = self.clone();
        for p in &mut m.pos {
            p[0] += offset.x;
            p[1] += offset.y;
            p[2] += offset.z;
        }
        m
    }

    pub fn transformed(&self, tf: Transform) -> MeshBuf {
        let mut m = self.clone();
        let mat = tf.to_matrix();
        let nmat = mat.inverse().transpose();
        for p in &mut m.pos {
            *p = mat.transform_point3(Vec3::from(*p)).to_array();
        }
        for n in &mut m.nrm {
            *n = nmat.transform_vector3(Vec3::from(*n)).normalize_or_zero().to_array();
        }
        m
    }

    pub fn build(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_indices(Indices::U32(self.idx))
    }

    /// Build with flat shading (faceted look).
    pub fn build_flat(self) -> Mesh {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_indices(Indices::U32(self.idx));
        m.duplicate_vertices();
        m.compute_flat_normals();
        m
    }
}

pub fn ico(radius: f32, sub: u32) -> Mesh {
    Sphere::new(radius).mesh().ico(sub).unwrap()
}

pub fn cone(radius: f32, height: f32, segs: u32) -> Mesh {
    Cone { radius, height }.mesh().resolution(segs).build()
}

pub fn cyl(radius: f32, height: f32, segs: u32) -> Mesh {
    Cylinder::new(radius, height).mesh().resolution(segs).build()
}

pub fn cuboid(x: f32, y: f32, z: f32) -> Mesh {
    Cuboid::new(x, y, z).mesh().build()
}

pub fn capsule(r: f32, len: f32) -> Mesh {
    Capsule3d::new(r, len).mesh().rings(2).latitudes(6).longitudes(8).build()
}

pub fn lin(hex: u32) -> LinearRgba {
    crate::util::lin_hex(hex)
}

pub fn mix(a: LinearRgba, b: LinearRgba, t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        1.0,
    ]
}
