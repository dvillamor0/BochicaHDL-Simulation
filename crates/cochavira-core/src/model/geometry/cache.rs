//! Caché de geometría resuelta -- lo que pediste: si un módulo (p. ej.
//! "and de 2 entradas, control=1") ya se generó y voxelizó una vez, las
//! siguientes instancias del mismo tipo reutilizan el resultado en vez
//! de volver a generar la malla y voxelizarla desde cero.
//!
//! Clave de caché: no es solo el nombre del módulo -- dos instancias del
//! mismo módulo con distinto estado de control (ver gates.rs, control=1
//! vs control=0 producen geometría DISTINTA) deben cachear por separado.
//! Por eso la clave combina tipo + los parámetros que de verdad cambian
//! la geometría resultante, no un identificador arbitrario.
//!
//! Ubicación real sugerida: crates/cochavira-core/src/model/geometry/cache.rs

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use super::stl::VoxelGrid;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey(String);

impl CacheKey {
    pub fn new(parts: &[&str]) -> Self {
        Self(parts.join("|"))
    }
}

#[derive(Default)]
pub struct GeometryCache {
    entries: RwLock<HashMap<CacheKey, Arc<VoxelGrid>>>,
    /// Contador de fallos de caché (generaciones reales) -- expuesto
    /// solo para poder probar en tests que la caché de verdad evita
    /// recomputar, no solo "no falla".
    misses: std::sync::atomic::AtomicUsize,
    hits: std::sync::atomic::AtomicUsize,
}

impl GeometryCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Devuelve la entrada cacheada si existe, o la calcula con `compute`,
    /// la guarda, y la devuelve. `compute` solo se ejecuta en caso de
    /// fallo de caché -- el costoso trabajo de generar+voxelizar el mesh
    /// no se repite para instancias repetidas del mismo tipo.
    pub fn get_or_compute(
        &self,
        key: CacheKey,
        compute: impl FnOnce() -> VoxelGrid,
    ) -> Arc<VoxelGrid> {
        if let Some(existing) = self.entries.read().unwrap().get(&key) {
            self.hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Arc::clone(existing);
        }
        // Recompute fuera del lock de lectura para no bloquear otras
        // lecturas mientras se genera (puede ser costoso: mesh + voxelizado).
        let computed = Arc::new(compute());
        self.misses.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let mut w = self.entries.write().unwrap();
        // Alguien pudo haber calculado la misma clave mientras tanto
        // (carrera benigna): quedarse con lo que ya esté, no duplicar.
        let entry = w.entry(key).or_insert(computed);
        Arc::clone(entry)
    }

    pub fn stats(&self) -> (usize, usize) {
        (
            self.hits.load(std::sync::atomic::Ordering::Relaxed),
            self.misses.load(std::sync::atomic::Ordering::Relaxed),
        )
    }

    pub fn len(&self) -> usize {
        self.entries.read().unwrap().len()
    }
}
