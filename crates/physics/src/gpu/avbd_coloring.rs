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
    ///
    /// Colours are assigned in body order with the smallest free colour
    /// (greedy). The neighbour scan considers only bodies that already have a
    /// colour: an uncoloured body has no colour to conflict with, and treating
    /// its default `0` as "takes colour 0" charged a chain `0-1-2-3` three
    /// colours instead of two. Lower colour counts mean fewer dispatches per
    /// iteration in the colour-ordered sweep, so the adjacency is built once
    /// instead of scanning every edge per body.
    pub fn color(body_count: usize, edges: &[GpuAvbdEdge]) -> Self {
        const UNCOLORED: usize = usize::MAX;
        let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); body_count];
        for edge in edges {
            if edge.a == edge.b || edge.a >= body_count || edge.b >= body_count {
                continue;
            }
            adjacency[edge.a].push(edge.b);
            adjacency[edge.b].push(edge.a);
        }
        for neighbours in &mut adjacency {
            neighbours.sort_unstable();
            neighbours.dedup();
        }
        let mut colors = vec![UNCOLORED; body_count];
        // One reused scratch buffer: `used[c]` marks a colour taken by an
        // already-coloured neighbour. Grown on demand, never per body.
        let mut used: Vec<bool> = Vec::new();
        for body in 0..body_count {
            for &neighbour in &adjacency[body] {
                let colour = colors[neighbour];
                if colour == UNCOLORED {
                    continue;
                }
                if used.len() <= colour {
                    used.resize(colour + 1, false);
                }
                used[colour] = true;
            }
            let free = used.iter().position(|taken| !taken).unwrap_or(used.len());
            colors[body] = free;
            used.clear();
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

    /// A chain is 2-colourable; the greedy pass must not spend a third colour
    /// on it. Fewer colours means fewer dispatches in the unified sweep, while
    /// the whole colour sequence still needs only one pose readback.
    #[test]
    fn chain_uses_two_colors() {
        for n in [2usize, 4, 10, 40] {
            let edges: Vec<_> = (0..n - 1).map(|i| GpuAvbdEdge::new(i, i + 1)).collect();
            let c = GpuAvbdColoring::color(n, &edges);
            assert_eq!(
                c.color_count(),
                2,
                "chain of {n} used {} colors",
                c.color_count()
            );
            for e in &edges {
                assert_ne!(c.colors()[e.a], c.colors()[e.b], "chain {n} edge {e:?}");
            }
        }
    }

    /// A grid is bipartite, so two colours suffice.
    #[test]
    fn grid_uses_two_colors() {
        let side = 4usize;
        let n = side * side;
        let mut edges = Vec::new();
        for row in 0..side {
            for col in 0..side {
                let i = row * side + col;
                if col + 1 < side {
                    edges.push(GpuAvbdEdge::new(i, i + 1));
                }
                if row + 1 < side {
                    edges.push(GpuAvbdEdge::new(i, i + side));
                }
            }
        }
        let c = GpuAvbdColoring::color(n, &edges);
        assert_eq!(c.color_count(), 2, "grid used {} colors", c.color_count());
        for e in &edges {
            assert_ne!(c.colors()[e.a], c.colors()[e.b]);
        }
    }

    /// A triangle needs three colours; the count must not exceed the
    /// chromatic number.
    #[test]
    fn triangle_uses_three_colors() {
        let edges = [
            GpuAvbdEdge::new(0, 1),
            GpuAvbdEdge::new(1, 2),
            GpuAvbdEdge::new(0, 2),
        ];
        let c = GpuAvbdColoring::color(3, &edges);
        assert_eq!(c.color_count(), 3);
    }

    /// Out-of-range endpoints must not panic or corrupt the colouring.
    #[test]
    fn out_of_range_endpoints_are_ignored() {
        let edges = [GpuAvbdEdge::new(0, 99), GpuAvbdEdge::new(5, 5)];
        let c = GpuAvbdColoring::color(3, &edges);
        assert_eq!(c.color_count(), 1);
    }
}
