use std::collections::{BTreeSet, HashMap, HashSet};

fn main() {
    let data = include_str!("input.txt");
    let mut rooms = Vec::new();
    let mut lines = data.lines();
    while let Some(room) = Room::parse_from_lines(&mut lines) {
        rooms.push(room);
    }
    let mut room_graphs = HashMap::<char, RoomGraphs>::new();
    for room in rooms {
        let graph = mundane_to_graph(&room.mundane);
        let graph = graph.reduce(room.mundane.len());
        room_graphs.insert(room.name, RoomGraphs {
            room,
            graphs: vec![graph],
        });
    }
    for level in 1..=9 {
        let room_keys = room_graphs.keys().cloned().collect::<Vec<char>>();
        for name in room_keys {
            //println!("Room {}", name);
            let graph = recursive_to_graph(&room_graphs[&name].room.recursive, &room_graphs, level);
            //println!("Graph: {:?}", graph);
            room_graphs.get_mut(&name).unwrap().graphs.push(graph);
        }
    }
    println!("Room graph T: {:?}", room_graphs[&'T'].graphs[9]);
}

#[derive(Debug, Clone)]
struct RoomGraphs {
    room: Room,
    graphs: Vec<Graph>
}


#[derive(Debug, Clone)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

impl Room {
    fn parse_from_lines(lines: &mut std::str::Lines<'_>) -> Option<Self> {
        let room = lines.next()?.chars().collect::<Vec<char>>();
        let name = room[6];
        lines.next();

        let mut recursive = Vec::new();
        loop {
            let line = lines.next()?.chars().collect::<Vec<char>>();
            if line.is_empty() {
                break;
            }
            recursive.push(line);
        }

        let mut mundane = Vec::new();
        loop {
            let Some(line) = lines.next() else {break};
            let line = line.chars().collect::<Vec<char>>();
            if line.is_empty() {
                break;
            }
            mundane.push(line);
        }
        lines.next();

        Some(Self {
            name,
            recursive,
            mundane,
        })
    }

}

impl std::fmt::Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Room {}:\n", self.name)?;
        write!(f, "Recursive:\n")?;
        for line in &self.recursive {
            for c in line {
                write!(f, "{}", c)?;
            }
            write!(f, "\n")?;
        }
        write!(f, "Mundane:\n")?;
        for line in &self.mundane {
            for c in line {
                write!(f, "{}", c)?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Vertex(usize, usize);

impl Vertex {
    fn distance(&self, other: &Self) -> usize {
        ((self.0 as isize - other.0 as isize).abs() + (self.1 as isize - other.1 as isize).abs()) as usize
    }
}

#[derive(Debug, Clone, Copy, Eq, Hash)]
struct VertexDistance {
    vertex: Vertex,
    distance: usize,
}

impl PartialEq for VertexDistance {
    fn eq(&self, other: &Self) -> bool {
        self.vertex == other.vertex && self.distance == other.distance
    }
}

impl PartialOrd for VertexDistance {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VertexDistance {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.distance
            .cmp(&other.distance)
            .then(self.vertex.cmp(&other.vertex))
    }
}

#[derive(Debug, Clone, Copy, Eq, Hash)]
struct Edge {
    a: Vertex,
    b: Vertex,
    distance: usize,
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        ((self.a == other.a && self.b == other.b) || (self.a == other.b && self.b == other.a))
            && self.distance == other.distance
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.eq(other) {
            return std::cmp::Ordering::Equal;
        }
        match self.distance.cmp(&other.distance) {
            std::cmp::Ordering::Equal => {
                return self.a.cmp(&other.a).then(self.b.cmp(&other.b));
            }
            other => return other,
        }
    }
}

#[derive(Debug, Clone)]
struct Graph {
    vertices: BTreeSet<Vertex>,
    edges: BTreeSet<Edge>,
}

impl Graph {

    fn from_edges(edges: BTreeSet<Edge>) -> Self {
        let mut vertices = BTreeSet::new();
        for edge in &edges {
            vertices.insert(edge.a);
            vertices.insert(edge.b);
        }
        Self {
            vertices: vertices,
            edges: edges,
        }
    }

    fn reduce(&self, size: usize) -> Self {
        // compute the set of edge nodes.
        let mut new_vertices = Vec::new();
        for &vertex in &self.vertices {
            if vertex.0 == 0 || vertex.1 == 0 || vertex.0 == size - 1 || vertex.1 == size - 1 {
                new_vertices.push(vertex);
            }
        }

        let mut new_edges = BTreeSet::new();
        for vertex in new_vertices.iter().copied() {
            let mut targets = Vec::new();
            for &other in new_vertices.iter() {
                if vertex != other {
                    targets.push(other);
                }
            }
            new_edges.extend(self.djikstra(vertex, targets));
        }

        Self::from_edges(new_edges)
    }

    fn djikstra(&self, start: Vertex, targets: Vec<Vertex>) -> Vec<Edge> {
        //println!("djikstra start: {:?}", start);
        let mut targets = targets.iter().collect::<BTreeSet<_>>();
        let mut dist = HashMap::new();
        let mut unvisited = BTreeSet::new();
        let mut output = Vec::new();

        dist.insert(start, 0);
        unvisited.insert(VertexDistance {
            vertex: start,
            distance: 0,
        });

        for vertex in &self.vertices {
            if vertex != &start {
                dist.insert(*vertex, usize::MAX);
                unvisited.insert(VertexDistance {
                    vertex: *vertex,
                    distance: usize::MAX,
                });
            }
        }

        while !unvisited.is_empty() && !targets.is_empty() {
            let current = unvisited.pop_first().unwrap();
            if current.distance == usize::MAX {
                break;
            }
            //println!("current: {:?}", current);
            let edge_iter = self.edges.iter().filter_map(|e| {
                if e.a == current.vertex {
                    Some((e.b, e.distance))
                } else if e.b == current.vertex {
                    Some((e.a, e.distance))
                } else {
                    None
                }
            });
            for (neighbor, distance) in edge_iter {
                let alt = dist.get(&current.vertex).unwrap() + distance;
                if alt < *dist.get(&neighbor).unwrap() {
                    dist.insert(neighbor, alt);
                    unvisited.replace(VertexDistance {
                        vertex: neighbor,
                        distance: alt,
                    });
                }
            }
            if targets.contains(&current.vertex) {
                targets.remove(&current.vertex);
                output.push(Edge {
                    a: start,
                    b: current.vertex,
                    distance: current.distance,
                })
            }
        }
        output
    }

    fn translate(&mut self, row: usize, col: usize) {
        let mut new_vertices = BTreeSet::new();
        for vertex in &self.vertices {
            let mut new_vertex = *vertex;
            new_vertex.0 += row;
            new_vertex.1 += col;
            new_vertices.insert(new_vertex);
        }
        let mut new_edges = BTreeSet::new();
        for edge in &self.edges {
            let mut new_edge = *edge;
            new_edge.a.0 += row;
            new_edge.a.1 += col;
            new_edge.b.0 += row;
            new_edge.b.1 += col;
            new_edges.insert(new_edge);
        }
        self.vertices = new_vertices;
        self.edges = new_edges;
    }

    fn extend(&mut self, other: &Graph) {
        self.vertices.extend(&other.vertices);
        self.edges.extend(&other.edges);
    }

    fn connect_adjacent(&mut self) {
        for &vertex_a in &self.vertices {
            for &vertext_b in &self.vertices {
                if vertex_a.distance(&vertext_b) == 1 {
                    self.edges.insert(Edge {
                        a: vertex_a,
                        b: vertext_b,
                        distance: 1,
                    });
                }
            }
        }
    }
}

fn mundane_to_graph(mundane: &Vec<Vec<char>>) -> Graph {
    let mut edges = HashSet::new();

    for (row_idx, row) in mundane.iter().enumerate() {
        for (col_idx, c) in row.iter().enumerate() {
            if *c == '.' {
                if row_idx > 0 && mundane[row_idx - 1][col_idx] == '.' {
                    edges.insert(Edge {
                        a: Vertex(row_idx, col_idx),
                        b: Vertex(row_idx - 1, col_idx),
                        distance: 1,
                    });
                }
                if col_idx > 0 && mundane[row_idx][col_idx - 1] == '.' {
                    edges.insert(Edge {
                        a: Vertex(row_idx, col_idx),
                        b: Vertex(row_idx, col_idx - 1),
                        distance: 1,
                    });
                }
                if row_idx + 1 < mundane.len() && mundane[row_idx + 1][col_idx] == '.' {
                    edges.insert(Edge {
                        a: Vertex(row_idx, col_idx),
                        b: Vertex(row_idx + 1, col_idx),
                        distance: 1,
                    });
                }
                if col_idx + 1 < row.len() && mundane[row_idx][col_idx + 1] == '.' {
                    edges.insert(Edge {
                        a: Vertex(row_idx, col_idx),
                        b: Vertex(row_idx, col_idx + 1),
                        distance: 1,
                    });
                }
            }
        }
    }

    Graph::from_edges(edges.into_iter().collect())
}

fn recursive_to_graph(recursive: &Vec<Vec<char>>, room_graphs: &HashMap<char, RoomGraphs>, level: usize) -> Graph {
    let mut new_graph = Graph {
        vertices: BTreeSet::new(),
        edges: BTreeSet::new(),
    };

    let units = recursive.len().pow(level as u32);
    for (row_idx, row) in recursive.iter().enumerate() {
        for (col_idx, c) in row.iter().enumerate() {
            let mut graph = room_graphs.get(c).unwrap().graphs[level - 1].clone();
            graph.translate(row_idx * units, col_idx * units);
            new_graph.extend(&graph);
        }
    }

    new_graph.connect_adjacent();
    new_graph.reduce(units * recursive.len())
}