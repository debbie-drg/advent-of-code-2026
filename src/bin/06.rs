use std::collections::{HashMap, HashSet};
use std::vec;

advent_of_code::solution!(6);

fn get_edge(instruction_line: &str) -> Option<HashSet<(u64, u64)>> {
    let (source, targets) = instruction_line.split_once("-")?;
    let source = source.parse::<u64>().ok()?;
    Some(
        targets
            .split(",")
            .filter_map(|element| element.parse::<u64>().ok())
            .map(|target| (source, target))
            .collect(),
    )
}

fn get_edges(instructions: &str) -> HashSet<(u64, u64)> {
    instructions
        .lines()
        .filter_map(get_edge)
        .flatten()
        .collect()
}

fn get_neighbours(edges: &HashSet<(u64, u64)>) -> HashMap<u64, HashSet<u64>> {
    let mut neighbours: HashMap<u64, HashSet<u64>> = HashMap::new();
    for &(a, b) in edges {
        neighbours.entry(a).or_default().insert(b);
        neighbours.entry(b).or_default().insert(a);
    }
    neighbours
}

fn get_vertices_per_degree(neighbours: &HashMap<u64, HashSet<u64>>, degree: usize) -> Vec<&u64> {
    neighbours
        .keys()
        .filter(|neighbour| neighbours[neighbour].len() == degree)
        .collect()
}

fn build_grid(neighbours: &HashMap<u64, HashSet<u64>>) -> Option<Vec<Vec<u64>>> {
    let grid_size = neighbours.len().isqrt();
    let mut grid = vec![vec![0u64; grid_size]; grid_size];
    let mut placed: HashSet<u64> = HashSet::new();

    // Top row
    let corner = *get_vertices_per_degree(neighbours, 2).into_iter().next()?;
    grid[0][0] = corner;
    placed.insert(corner);

    // Now we place the first line, along the border
    for pos in 1..grid_size {
        let previous = grid[0][pos - 1];
        let next = *neighbours[&previous]
            .iter()
            .find(|vertex| !placed.contains(*vertex) && neighbours[*vertex].len() < 4)?;
        grid[0][pos] = next;
        placed.insert(next);
    }

    // For the remaining of the grid, we only need to place the only remaining unplaced neighbour
    // below each placed vertex
    for row in 1..grid_size {
        for col in 0..grid_size {
            let above = grid[row - 1][col];
            let next = *neighbours[&above]
                .iter()
                .find(|vertex| !placed.contains(*vertex))?;
            grid[row][col] = next;
            placed.insert(next);
        }
    }
    Some(grid)
}

pub fn part_one(input: &str) -> Option<u64> {
    let edges = get_edges(input);
    let neighbours = get_neighbours(&edges);
    let grid = build_grid(&neighbours)?;
    Some(grid[grid.len() / 2][grid.len() / 2])
}

pub fn part_two(input: &str) -> Option<String> {
    let edges = get_edges(input);
    let neighbours = get_neighbours(&edges);
    let grid = build_grid(&neighbours)?;
    let coordinates_to_find: HashSet<u64> = HashSet::from([1, 2, 3, 2026]);
    let mut coordinates = HashMap::new();
    for (row_index, row) in grid.iter().enumerate() {
        for (col_index, item) in row.iter().enumerate() {
            if coordinates_to_find.contains(item) {
                coordinates.insert(item, (row_index as i64, col_index as i64));
            }
        }
    }
    let [node_1, node_2, node_3, node_2026] = [1, 2, 3, 2026].map(|node| coordinates[&node]);

    // If the orders for the first coordinate don't match the correct ones in either
    // direction, we need to swap the variables
    let swap =
        !(node_2.0 < node_1.0 && node_1.0 < node_3.0 || node_3.0 < node_1.0 && node_1.0 < node_2.0);
    let orient = |(a, b)| if swap { (b, a) } else { (a, b) };
    let [node_1, node_2, node_3, node_2026] = [node_1, node_2, node_3, node_2026].map(orient);

    // Now that the order is correct, we need to see if we need to revert the orientation
    // in each axis, which we do by changing the sign if needed
    let sign_x = if node_2.0 < node_1.0 { 1 } else { -1 };
    let sign_y = if node_1.1 < node_3.1 { 1 } else { -1 };

    // And we can get the final coordinates by applying the same transform needed for
    // other nodes, for example node_1
    let x = 47 + sign_x * (node_2026.0 - node_1.0);
    let y = 30 + sign_y * (node_2026.1 - node_1.1);
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
