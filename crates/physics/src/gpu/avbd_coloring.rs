//! Race-free graph coloring for parallel AVBD primal sweeps.
//!
//! Bodies sharing a constraint edge must never be updated in parallel. Greedy
//! coloring assigns each body a color such that no edge has equal colors on both
//! ends; a parallel sweep can then dispatch one color at a time.

/// One undirected constraint edge between two body indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GpuAvbdEdge {
    /// First body index.
    pub a: usize,
    /// Second body index.
    pub b: usize,
}

impl GpuAvbdEdge {
    /// Build an undirected edge; endpoint order does not affect coloring.
    pub fn new(a: usize, b: usize) -> Self {
        if a <= b {
            Self { a, b }
        } else {
            Self { a: b, b: a }
        }
    }
}

/// Greedy graph coloring result for a primal sweep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuAvbdColoring {
    colors: Vec<usize>,
    order: Vec<usize>,
}

impl GpuAvbdColoring {
    /// Color `body_count` bodies so no edge connects equal colors.
    ///
    /// Self-edges are ignored; duplicate edges do not affect the result.
    pub fn color(body_count: usize, edges: &[GpuAvbdEdge]) -> Self {
        let mut edges = edges.to_vec();
        edges.sort_unstable();
        edges.dedup();
        let mut colors = vec![0usize; body_count];
        for body in 0..body_count {
            let mut used = vec![false; body_count];
            for edge in edges.iter().filter(|e| e.a == body || e.b == body) {
                let other = if edge.a == body { edge.b } else { edge.a };
                if other >= body_count || other == body {
                    continue;
                }
                if let Some(slot) = used.get_mut(colors[other]) {
                    *slot = true;
                }
            }
            colors[body] = used.iter().position(|used| !used).unwrap_or(body_count);
        }
        let mut order: Vec<usize> = (0..body_count).collect();
        order.sort_by_key(|&body| (colors[body], body));
        Self { colors, order }
    }

    /// Number of colors.
    pub fn color_count(&self) -> usize {
        self.colors.iter().max().map_or(0, |max| max + 1)
    }

    /// Color per body.
    pub fn colors(&self) -> &[usize] {
        &self.colors
    }

    /// Bodies ordered by `(color, body_index)` for color-by-color dispatch.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Bodies in one color, in body-index order.
    pub fn bodies_in_color(&self, color: usize) -> Vec<usize> {
        self.order
            .iter()
            .copied()
            .filter(|&body| self.colors[body] == color)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_edges_uses_one_color() {
        let c = GpuAvbdColoring::color(4, &[]);
        assert_eq!(c.color_count(), 1);
        assert_eq!(c.colors(), &[0, 0, 0, 0]);
        assert_eq!(c.order(), &[0, 1, 2, 3]);
    }

    #[test]
    fn shared_body_gets_distinct_colors() {
        let edges = [
            GpuAvbdEdge::new(0, 1),
            GpuAvbdEdge::new(1, 2),
            GpuAvbdEdge::new(0, 1),
        ];
        let c = GpuAvbdColoring::color(3, &edges);
        for e in edges {
            assert_ne!(c.colors()[e.a], c.colors()[e.b]);
        }
        assert_eq!(c.order().len(), 3);
    }

    #[test]
    fn reverse_endpoint_order_is_same_edge() {
        assert_eq!(GpuAvbdEdge::new(2, 1), GpuAvbdEdge::new(1, 2));
    }
}
