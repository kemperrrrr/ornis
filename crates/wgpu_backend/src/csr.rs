//! Compressed sparse row adjacency for endpoint-indexed GPU work.
//!
//! GPU-driven solvers often keep one record per constraint and a per-node
//! range of incidents. This module builds that index independently of the
//! record layout: callers map the returned edge indices to their own packed
//! records and upload both the records and [`CsrRange`] values to the device.

/// One contiguous range in the indices returned by [`CsrAdjacency::into_parts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsrRange {
    /// First incident-edge slot.
    pub start: u32,
    /// Number of incident edges.
    pub count: u32,
}

/// Stable endpoint-to-edge adjacency in compressed sparse row form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsrAdjacency {
    indices: Vec<u32>,
    ranges: Vec<CsrRange>,
}

impl CsrAdjacency {
    /// Consume the adjacency into `(indices, ranges)` for packing or upload.
    #[must_use]
    pub fn into_parts(self) -> (Vec<u32>, Vec<CsrRange>) {
        (self.indices, self.ranges)
    }
}

/// Why endpoint adjacency could not be represented with `u32` GPU indices.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CsrError {
    /// An edge names an endpoint outside `0..node_count`.
    #[error("endpoint {endpoint} is outside 0..{node_count}")]
    EndpointOutOfBounds {
        /// Invalid endpoint value.
        endpoint: u32,
        /// Number of endpoints in the graph.
        node_count: usize,
    },
    /// An edge or CSR slot index does not fit the `u32` device ABI.
    #[error("index {0} does not fit the u32 device ABI")]
    IndexOverflow(usize),
}

/// Build stable CSR adjacency from undirected `(a, b)` edges.
///
/// Each edge appears once in each endpoint's range, except a self-edge, which
/// appears only once. Duplicate edges remain distinct records. Empty ranges
/// are retained, so the returned ranges contain `node_count` elements.
///
/// # Errors
///
/// Returns [`CsrError::EndpointOutOfBounds`] for an invalid endpoint or
/// [`CsrError::IndexOverflow`] when an index cannot cross the `u32` device ABI.
pub fn endpoint_adjacency(
    node_count: usize,
    edges: &[(u32, u32)],
) -> Result<CsrAdjacency, CsrError> {
    let mut ranges = vec![CsrRange { start: 0, count: 0 }; node_count];
    for &(a, b) in edges {
        count_incident(&mut ranges, node_count, a)?;
        if a != b {
            count_incident(&mut ranges, node_count, b)?;
        }
    }

    let mut total = 0usize;
    for range in &mut ranges {
        range.start = checked_index(total)?;
        total = total
            .checked_add(range.count as usize)
            .ok_or(CsrError::IndexOverflow(total))?;
        // Reuse `count` as the write cursor while filling, then restore it.
        range.count = range.start;
    }

    let mut indices = vec![0; total];
    for (index, &(a, b)) in edges.iter().enumerate() {
        let edge = checked_index(index)?;
        write_incident(&mut ranges, &mut indices, a, edge);
        if a != b {
            write_incident(&mut ranges, &mut indices, b, edge);
        }
    }
    for range in &mut ranges {
        range.count = checked_index((range.count - range.start) as usize)?;
    }
    Ok(CsrAdjacency { indices, ranges })
}

fn checked_index(index: usize) -> Result<u32, CsrError> {
    u32::try_from(index).map_err(|_| CsrError::IndexOverflow(index))
}

fn count_incident(
    ranges: &mut [CsrRange],
    node_count: usize,
    endpoint: u32,
) -> Result<(), CsrError> {
    let Some(range) = ranges.get_mut(endpoint as usize) else {
        return Err(CsrError::EndpointOutOfBounds {
            endpoint,
            node_count,
        });
    };
    range.count = checked_index(range.count as usize + 1)?;
    Ok(())
}

fn write_incident(ranges: &mut [CsrRange], indices: &mut [u32], endpoint: u32, edge: u32) {
    let range = &mut ranges[endpoint as usize];
    indices[range.count as usize] = edge;
    range.count += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_stable_ranges_and_keeps_self_edges_once() {
        let (indices, ranges) = endpoint_adjacency(4, &[(0, 1), (1, 2), (0, 2), (3, 3)])
            .expect("valid graph")
            .into_parts();
        assert_eq!(indices, [0, 2, 0, 1, 1, 2, 3]);
        assert_eq!(
            ranges,
            &[
                CsrRange { start: 0, count: 2 },
                CsrRange { start: 2, count: 2 },
                CsrRange { start: 4, count: 2 },
                CsrRange { start: 6, count: 1 },
            ]
        );
    }

    #[test]
    fn empty_graph_keeps_empty_node_ranges() {
        let (indices, ranges) = endpoint_adjacency(2, &[])
            .expect("empty graph")
            .into_parts();
        assert!(indices.is_empty());
        assert_eq!(ranges, [CsrRange { start: 0, count: 0 }; 2]);
    }

    #[test]
    fn invalid_endpoint_is_an_error() {
        assert_eq!(
            endpoint_adjacency(2, &[(0, 2)]),
            Err(CsrError::EndpointOutOfBounds {
                endpoint: 2,
                node_count: 2,
            })
        );
    }
}
