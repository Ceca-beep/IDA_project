use std::collections::HashSet;
use std::fmt;


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Open,
    Wall,
    Start,
    End,
}

impl Cell {
    fn from_char(c: char) -> Cell {
        match c {
            '.' => Cell::Open,
            '#' => Cell::Wall,
            'S' => Cell::Start,
            'E' => Cell::End,
            _   => panic!("Unknown map character: '{}'", c),
        }
    }
}


#[derive(Clone, Copy, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    
    fn apply(self, col: usize, row: usize, cols: usize, rows: usize) -> Option<(usize, usize)> {
        let (nc, nr) = match self {
            Direction::Up    => (col, row.checked_sub(1)?),
            Direction::Down  => (col, row + 1),
            Direction::Left  => (col.checked_sub(1)?, row),
            Direction::Right => (col + 1, row),
        };
        if nc < cols && nr < rows { Some((nc, nr)) } else { None }
    }
}

struct Grid {
    cells: Vec<Cell>,
    cols:  usize,
    rows:  usize,
    start: (usize, usize),
    end:   (usize, usize),
}

impl Grid {
    fn parse(input: &str) -> Grid {
        let lines: Vec<&str> = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();

       
        let lines: Vec<String> = lines.iter().map(|l| l.replace(' ', "")).collect();

        let rows = lines.len();
        let cols = lines[0].len();
        let mut cells = Vec::with_capacity(rows * cols);
        let mut start = (0, 0);
        let mut end   = (0, 0);

        for (row, line) in lines.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let cell = Cell::from_char(ch);
                if cell == Cell::Start { start = (col, row); }
                if cell == Cell::End   { end   = (col, row); }
                cells.push(cell);
            }
        }

        Grid { cells, cols, rows, start, end }
    }

    fn get(&self, col: usize, row: usize) -> Cell {
        self.cells[row * self.cols + col]
    }

    fn is_walkable(&self, col: usize, row: usize) -> bool {
        !matches!(self.get(col, row), Cell::Wall)
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let ch = match self.get(col, row) {
                    Cell::Open  => '.',
                    Cell::Wall  => '#',
                    Cell::Start => 'S',
                    Cell::End   => 'E',
                };
                write!(f, "{} ", ch)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}



fn heuristic(col: usize, row: usize, goal: (usize, usize)) -> u32 {
    let dx = (col as i32 - goal.0 as i32).unsigned_abs();
    let dy = (row as i32 - goal.1 as i32).unsigned_abs();
    dx + dy
}



/// Result of one forward-walk attempt.

enum WalkResult {
    
    Solved(Vec<(usize, usize)>),
    Stuck(u32),
}

struct Solver<'a> {
    grid: &'a Grid,
}

impl<'a> Solver<'a> {
    fn new(grid: &'a Grid) -> Self {
        Solver { grid }
    }

    
    fn solve(&self) -> Option<Vec<(usize, usize)>> {
        let (sc, sr) = self.grid.start;
        let goal     = self.grid.end;

        
        let mut threshold = heuristic(sc, sr, goal);


        let max_threshold = (self.grid.cols * self.grid.rows) as u32;

        loop {
            println!("  [IDA*] threshold = {}", threshold);

            match self.walk(threshold) {
                WalkResult::Solved(path) => return Some(path),
                WalkResult::Stuck(next_t) => {
                    if next_t > max_threshold {
                        return None;
                    }
                    threshold = next_t;
                }
            }
        }
    }


    fn walk(&self, threshold: u32) -> WalkResult {
        let goal = self.grid.end;

     
        let mut visited: HashSet<(usize, usize)> = HashSet::new();
        let mut path: Vec<(usize, usize)>         = Vec::new();

        let (sc, sr) = self.grid.start;
        let mut current = (sc, sr);

        visited.insert(current);
        path.push(current);

        let mut min_pruned = u32::MAX;

        loop {
            let (col, row) = current;
            let g = path.len() as u32 - 1; 

            if current == goal {
                return WalkResult::Solved(path);
            }

            // Find the best unvisited neighbour 
            // "Best" = lowest f = g+1 + h(neighbour), within the threshold.
            // No backtracking — if no valid neighbour exists, we give up.
            let mut best: Option<((usize, usize), u32)> = None;

            for dir in Direction::ALL {
                let Some((nc, nr)) = dir.apply(col, row, self.grid.cols, self.grid.rows) else {
                    continue;
                };

                if !self.grid.is_walkable(nc, nr) { continue; }
                if visited.contains(&(nc, nr))     { continue; }

                let f = (g + 1) + heuristic(nc, nr, goal);

                if f > threshold {
                    // Record the pruned cost so the outer loop can raise
                    // the threshold to this value on the next iteration.
                    if f < min_pruned { min_pruned = f; }
                    continue;
                }

                // Among candidates within the threshold, prefer the lowest f.
                let is_better = best.as_ref().map_or(true, |&(_, bf)| f < bf);
                if is_better {
                    best = Some(((nc, nr), f));
                }
            }

            match best {
                Some((next_pos, _)) => {
                    // Move forward — no backtracking, ever.
                    visited.insert(next_pos);
                    path.push(next_pos);
                    current = next_pos;
                }
                None => {
                    // Dead end with no valid forward move — walk fails.
                    return WalkResult::Stuck(min_pruned);
                }
            }
        }
    }
}


fn print_solution(grid: &Grid, path: &[(usize, usize)]) {
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let pos = (col, row);
            let ch = if pos == grid.start {
                'S'
            } else if pos == grid.end {
                'E'
            } else if path.contains(&pos) {
                '*'
            } else {
                match grid.get(col, row) {
                    Cell::Wall => '#',
                    _          => '.',
                }
            };
            print!("{} ", ch);
        }
        println!();
    }
}



fn main() {

    let map = "
        S . . # .
    . # . # .
    . # . . .
    . . # . .
    # . . . E
    ";

    let grid = Grid::parse(map);

    println!("Labyrinth:");
    println!("{}", grid);
    println!("Start : {:?}", grid.start);
    println!("End   : {:?}\n", grid.end);

    let solver = Solver::new(&grid);

    match solver.solve() {
        Some(path) => {
            println!("\n✓ Solution found in {} steps!\n", path.len() - 1);
            println!("Path (col, row):\n{:?}\n", path);
            println!("Solution map ('*' = path taken):");
            print_solution(&grid, &path);
        }
        None => {
            println!("\n✗ No solution found.");
            println!("  This labyrinth likely requires backtracking to solve.");
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heuristic_zero_at_goal() {
        assert_eq!(heuristic(2, 3, (2, 3)), 0);
    }

    #[test]
    fn test_heuristic_distance() {
        assert_eq!(heuristic(0, 0, (3, 4)), 7);
    }

    #[test]
    fn test_straight_corridor() {
        let map = "S . . . E";
        let grid = Grid::parse(map);
        let solver = Solver::new(&grid);
        let path = solver.solve().expect("straight corridor must be solved");
        assert_eq!(path.len() - 1, 4);
    }

    #[test]
    fn test_walled_off_no_solution() {
        let map = "
            S . .
            # # #
            . . E
        ";
        let grid = Grid::parse(map);
        let solver = Solver::new(&grid);
        assert!(solver.solve().is_none());
    }

    #[test]
    fn test_single_turn() {
        let map = "
            S . .
            # # .
            # # E
        ";
        let grid = Grid::parse(map);
        let solver = Solver::new(&grid);
        assert!(solver.solve().is_some());
    }
}


// example that fails
// S . . # .
// . # . # .
// . # . . .
// . . # . .
// # . . . E
