//! Read-only scene queries bound to [`SequentialImpulseEngine`].

pub use ornis_physics_query::{
    PointProjection, QueryFilter, QueryPipeline, QueryPredicate, QueryTreeView,
};

use glam::{Quat, Vec3};

use crate::body::BodyHandle;
use crate::errors::QueryError;
use crate::math::{AABB, Ray, RaycastHit};
use crate::sequential_impulse::SequentialImpulseEngine;
use crate::shape::Shape;

impl SequentialImpulseEngine {
    /// Live-tree query view when the broadphase is tree-backed and fresh;
    /// `None` is the explicit brute-force path (non-tree backend, stale
    /// tree, topology change).
    fn query_tree_view(&self) -> Option<QueryTreeView<'_>> {
        let tree = self.broadphase_tree_for_query()?;
        QueryTreeView::try_bind(&self.bodies, tree)
    }

    /// Closest ray hit with the surface normal (see [`RaycastHit`]);
    /// read-only: poses, sleep state and caches are untouched, nothing wakes.
    ///
    /// Served by the live broadphase tree when it is tree-backed and
    /// fresh, otherwise by the brute-force [`QueryPipeline`] — identical
    /// results either way (the tree only prunes).
    ///
    /// # Errors
    ///
    /// [`QueryError::InvalidInput`] for a non-finite/zero direction or a
    /// bad `max_dist`.
    pub fn query_cast_ray(
        &self,
        ray: &Ray,
        max_dist: f32,
        filter: &QueryFilter,
    ) -> Result<Option<RaycastHit>, QueryError> {
        if let Some(view) = self.query_tree_view() {
            return view.cast_ray(ray, max_dist, filter);
        }
        QueryPipeline::new().cast_ray(&self.bodies, ray, max_dist, filter)
    }

    /// Every ray hit, stable-sorted by distance; read-only (see
    /// [`QueryPipeline::intersect_ray`]). Tree-accelerated when the live
    /// broadphase is tree-backed and fresh, brute-force otherwise.
    ///
    /// # Errors
    ///
    /// [`QueryError::InvalidInput`] for a non-finite/zero direction or a
    /// bad `max_dist`.
    pub fn query_intersect_ray(
        &self,
        ray: &Ray,
        max_dist: f32,
        filter: &QueryFilter,
    ) -> Result<Vec<RaycastHit>, QueryError> {
        if let Some(view) = self.query_tree_view() {
            return view.intersect_ray(ray, max_dist, filter);
        }
        QueryPipeline::new().intersect_ray(&self.bodies, ray, max_dist, filter)
    }

    /// Handles of every body containing `point`; read-only (see
    /// [`QueryPipeline::intersect_point`]). Tree-accelerated when the live
    /// broadphase is tree-backed and fresh, brute-force otherwise.
    pub fn query_intersect_point(&self, point: Vec3, filter: &QueryFilter) -> Vec<BodyHandle> {
        if let Some(view) = self.query_tree_view() {
            return view.intersect_point(point, filter);
        }
        QueryPipeline::new().intersect_point(&self.bodies, point, filter)
    }

    /// Handles of every body whose AABB overlaps `query`; read-only (see
    /// [`QueryPipeline::intersect_aabb`]). Tree-accelerated when the live
    /// broadphase is tree-backed and fresh, brute-force otherwise.
    pub fn query_intersect_aabb(&self, query: &AABB, filter: &QueryFilter) -> Vec<BodyHandle> {
        if let Some(view) = self.query_tree_view() {
            return view.intersect_aabb(query, filter);
        }
        QueryPipeline::new().intersect_aabb(&self.bodies, query, filter)
    }

    /// Closest surface projection of `point`; read-only (see
    /// [`QueryPipeline::project_point`]). Tree-accelerated when the live
    /// broadphase is tree-backed and fresh, brute-force otherwise.
    pub fn query_project_point(
        &self,
        point: Vec3,
        filter: &QueryFilter,
    ) -> Option<PointProjection> {
        if let Some(view) = self.query_tree_view() {
            return view.project_point(point, filter);
        }
        QueryPipeline::new().project_point(&self.bodies, point, filter)
    }

    /// Linear shape sweep along `displacement`; read-only (see
    /// [`QueryPipeline::cast_shape`]). Tree-accelerated when the live
    /// broadphase is tree-backed and fresh, brute-force otherwise.
    pub fn query_cast_shape(
        &self,
        shape: &Shape,
        position: Vec3,
        orientation: Quat,
        displacement: Vec3,
        filter: &QueryFilter,
    ) -> Option<RaycastHit> {
        if let Some(view) = self.query_tree_view() {
            return view.cast_shape(shape, position, orientation, displacement, filter);
        }
        QueryPipeline::new().cast_shape(
            &self.bodies,
            shape,
            position,
            orientation,
            displacement,
            filter,
        )
    }

    /// Handles of every body overlapping `shape` at the given pose;
    /// read-only (see [`QueryPipeline::intersect_shape`]).
    /// Tree-accelerated when the live broadphase is tree-backed and fresh,
    /// brute-force otherwise.
    pub fn query_intersect_shape(
        &self,
        shape: &Shape,
        position: Vec3,
        orientation: Quat,
        filter: &QueryFilter,
    ) -> Vec<BodyHandle> {
        if let Some(view) = self.query_tree_view() {
            return view.intersect_shape(shape, position, orientation, filter);
        }
        QueryPipeline::new().intersect_shape(&self.bodies, shape, position, orientation, filter)
    }
}
