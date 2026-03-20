use std::collections::{HashMap, HashSet};

use pot_parser::ParsedFile;

/// A directed graph of function calls within a single file.
///
/// Nodes are function names; an edge from A to B means "A calls B".
/// Only calls to functions defined in the same file are tracked.
pub struct CallGraph {
    /// function name -> set of called function names
    pub edges: HashMap<String, HashSet<String>>,
    /// Function name to `(start_line, end_line)` mapping.
    pub locations: HashMap<String, (usize, usize)>,
}

impl CallGraph {
    /// Build a call graph from a parsed file.
    ///
    /// Only edges to functions defined in the same file are included.
    #[must_use]
    pub fn build(parsed: &ParsedFile) -> Self {
        let known_functions: HashSet<String> = parsed
            .functions
            .iter()
            .filter_map(|f| f.name.clone())
            .collect();

        let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
        let mut locations = HashMap::new();

        for func in &parsed.functions {
            if let Some(ref name) = func.name {
                locations.insert(name.clone(), (func.start_line, func.end_line));

                let callees: HashSet<String> = func
                    .calls
                    .iter()
                    .filter_map(|c| {
                        let callee = strip_receiver(&c.callee);
                        if known_functions.contains(callee) {
                            Some(callee.to_string())
                        } else {
                            None
                        }
                    })
                    .collect();

                edges.insert(name.clone(), callees);
            }
        }

        Self { edges, locations }
    }

    /// Find all cycles using **iterative** DFS (no recursion — we practice what we preach).
    ///
    /// Returns a list of cycles, where each cycle is a list of function names
    /// forming the cycle. A direct recursion cycle has length 1.
    #[must_use]
    pub fn find_cycles(&self) -> Vec<Vec<String>> {
        let mut cycles = Vec::new();
        let mut global_visited: HashSet<String> = HashSet::new();

        for start in self.edges.keys() {
            if global_visited.contains(start) {
                continue;
            }

            // Iterative DFS with explicit path tracking.
            // Stack frames: (node, path_so_far, iterator index into sorted neighbors)
            let mut stack: Vec<(String, Vec<String>, usize)> = Vec::new();
            let mut on_path: HashSet<String> = HashSet::new();

            on_path.insert(start.clone());
            stack.push((start.clone(), vec![start.clone()], 0));

            while let Some((node, path, idx)) = stack.last_mut() {
                let neighbors: Vec<String> = self
                    .edges
                    .get(node.as_str())
                    .map(|s| {
                        let mut v: Vec<String> = s.iter().cloned().collect();
                        v.sort();
                        v
                    })
                    .unwrap_or_default();

                if *idx >= neighbors.len() {
                    // Backtrack: pop this node off the path
                    let popped_node = node.clone();
                    global_visited.insert(popped_node.clone());
                    on_path.remove(&popped_node);
                    stack.pop();
                    continue;
                }

                let neighbor = neighbors[*idx].clone();
                *idx += 1;

                if on_path.contains(&neighbor) {
                    // Found a cycle
                    if let Some(start_idx) = path.iter().position(|n| *n == neighbor) {
                        let cycle: Vec<String> = path[start_idx..].to_vec();
                        // Deduplicate: normalize cycle by rotating to smallest element
                        if !has_equivalent_cycle(&cycles, &cycle) {
                            cycles.push(cycle);
                        }
                    }
                } else if !global_visited.contains(&neighbor) {
                    let mut new_path = path.clone();
                    new_path.push(neighbor.clone());
                    on_path.insert(neighbor.clone());
                    stack.push((neighbor, new_path, 0));
                }
            }
        }

        cycles
    }
}

/// Check whether `cycles` already contains a cycle equivalent to `candidate`.
///
/// Two cycles are equivalent if they contain the same set of nodes and have
/// the same length (they represent the same strongly-connected component).
fn has_equivalent_cycle(cycles: &[Vec<String>], candidate: &[String]) -> bool {
    cycles.iter().any(|c| {
        c.len() == candidate.len() && candidate.iter().all(|n| c.contains(n))
    })
}

/// Strip a receiver prefix from a callee name.
///
/// `"self.foo"` -> `"foo"`, `"this.bar"` -> `"bar"`, `"foo"` -> `"foo"`.
fn strip_receiver(callee: &str) -> &str {
    callee
        .rfind('.')
        .map_or(callee, |pos| &callee[pos + 1..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_receiver_plain() {
        assert_eq!(strip_receiver("foo"), "foo");
    }

    #[test]
    fn strip_receiver_self() {
        assert_eq!(strip_receiver("self.foo"), "foo");
    }

    #[test]
    fn strip_receiver_this() {
        assert_eq!(strip_receiver("this.bar"), "bar");
    }

    #[test]
    fn strip_receiver_chained() {
        assert_eq!(strip_receiver("a.b.c"), "c");
    }
}
