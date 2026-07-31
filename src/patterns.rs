//! Classic Conway's Game of Life organisms, defined as lists of live-cell
//! offsets relative to an (ox, oy) origin. Every pattern below was checked
//! with an independent simulation before being written here (correct period
//! and, for spaceships, correct displacement per period).

pub type Cells = Vec<(i32, i32)>;

fn offset(cells: &[(i32, i32)], ox: i32, oy: i32) -> Cells {
    cells.iter().map(|(x, y)| (x + ox, y + oy)).collect()
}

// ---------- Still lifes ----------

pub fn block(ox: i32, oy: i32) -> Cells {
    offset(&[(0, 0), (1, 0), (0, 1), (1, 1)], ox, oy)
}

pub fn beehive(ox: i32, oy: i32) -> Cells {
    offset(
        &[(1, 0), (2, 0), (0, 1), (3, 1), (1, 2), (2, 2)],
        ox,
        oy,
    )
}

pub fn loaf(ox: i32, oy: i32) -> Cells {
    offset(
        &[(1, 0), (2, 0), (0, 1), (3, 1), (1, 2), (3, 2), (2, 3)],
        ox,
        oy,
    )
}

pub fn boat(ox: i32, oy: i32) -> Cells {
    offset(&[(0, 0), (1, 0), (0, 1), (2, 1), (1, 2)], ox, oy)
}

pub fn tub(ox: i32, oy: i32) -> Cells {
    offset(&[(1, 0), (0, 1), (2, 1), (1, 2)], ox, oy)
}

// ---------- Oscillators ----------

pub fn blinker(ox: i32, oy: i32) -> Cells {
    offset(&[(0, 0), (0, 1), (0, 2)], ox, oy)
}

pub fn toad(ox: i32, oy: i32) -> Cells {
    offset(&[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)], ox, oy)
}

pub fn beacon(ox: i32, oy: i32) -> Cells {
    offset(
        &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (3, 2), (2, 3), (3, 3)],
        ox,
        oy,
    )
}

/// Period-3 oscillator, 13x13 bounding box, 48 cells. Verified by
/// simulation to return to its initial state after exactly 3 generations.
pub fn pulsar(ox: i32, oy: i32) -> Cells {
    let arm_rows = [0, 5, 7, 12];
    let arm_cols = [2, 3, 4, 8, 9, 10];
    let side_rows = [2, 3, 4, 8, 9, 10];
    let side_cols = [0, 5, 7, 12];

    let mut cells = Vec::new();
    for &r in &arm_rows {
        for &c in &arm_cols {
            cells.push((c, r));
        }
    }
    for &r in &side_rows {
        for &c in &side_cols {
            cells.push((c, r));
        }
    }
    offset(&cells, ox, oy)
}

/// Period-15 oscillator, 10x3 bounding box, 12 cells. Verified by
/// simulation to return to its initial state after exactly 15 generations.
pub fn pentadecathlon(ox: i32, oy: i32) -> Cells {
    let mut cells = Vec::new();
    for &x in &[2, 7] {
        cells.push((x, 0));
        cells.push((x, 2));
    }
    for &x in &[0, 1, 3, 4, 5, 6, 8, 9] {
        cells.push((x, 1));
    }
    offset(&cells, ox, oy)
}

// ---------- Spaceships ----------

/// Period-4 spaceship, moves by (+1,+1) every 4 generations.
pub fn glider(ox: i32, oy: i32) -> Cells {
    offset(&[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)], ox, oy)
}

/// Lightweight spaceship. Period-4, moves by (-2,0) every 4 generations.
pub fn lwss(ox: i32, oy: i32) -> Cells {
    offset(
        &[
            (1, 0), (4, 0),
            (0, 1),
            (0, 2), (4, 2),
            (0, 3), (1, 3), (2, 3), (3, 3),
        ],
        ox,
        oy,
    )
}

/// Middleweight spaceship. Period-4, moves by (-2,0) every 4 generations.
pub fn mwss(ox: i32, oy: i32) -> Cells {
    offset(
        &[
            (3, 0),
            (1, 1), (5, 1),
            (0, 2),
            (0, 3), (5, 3),
            (0, 4), (1, 4), (2, 4), (3, 4), (4, 4),
        ],
        ox,
        oy,
    )
}

/// Heavyweight spaceship. Period-4, moves by (-2,0) every 4 generations.
pub fn hwss(ox: i32, oy: i32) -> Cells {
    offset(
        &[
            (3, 0), (4, 0),
            (1, 1), (6, 1),
            (0, 2),
            (0, 3), (6, 3),
            (0, 4), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4),
        ],
        ox,
        oy,
    )
}

// ---------- Guns ----------

/// Gosper Glider Gun. 36 cells; fires a new glider every 30 generations
/// forever. Verified by simulation (population grows by exactly 5 cells
/// every 30 generations, matching one glider emitted per cycle).
pub fn gosper_glider_gun(ox: i32, oy: i32) -> Cells {
    offset(
        &[
            (24, 0),
            (22, 1), (24, 1),
            (12, 2), (13, 2), (20, 2), (21, 2), (34, 2), (35, 2),
            (11, 3), (15, 3), (20, 3), (21, 3), (34, 3), (35, 3),
            (0, 4), (1, 4), (10, 4), (16, 4), (20, 4), (21, 4),
            (0, 5), (1, 5), (10, 5), (14, 5), (16, 5), (17, 5), (22, 5), (24, 5),
            (10, 6), (16, 6), (24, 6),
            (11, 7), (15, 7),
            (12, 8), (13, 8),
        ],
        ox,
        oy,
    )
}

/// Creative initial state ("Estacion Conway"): a full board laid out with
/// still lifes, oscillators, spaceships and a Gosper glider gun, designed
/// for a 100x100 framebuffer.
pub fn initial_state() -> Cells {
    let mut cells = Vec::new();

    // Gosper glider gun in the top-left corner, firing gliders diagonally
    // across the whole board.
    cells.extend(gosper_glider_gun(2, 2));

    // Still lifes, top-right row.
    cells.extend(block(45, 2));
    cells.extend(beehive(52, 2));
    cells.extend(loaf(60, 2));
    cells.extend(boat(68, 2));
    cells.extend(tub(75, 2));

    // Oscillators, upper-middle row.
    cells.extend(blinker(45, 12));
    cells.extend(toad(52, 12));
    cells.extend(beacon(60, 12));
    cells.extend(pulsar(68, 10));
    cells.extend(pentadecathlon(84, 12));

    // Spaceship squadron, right side, traveling left across the board.
    cells.extend(lwss(92, 40));
    cells.extend(mwss(90, 50));
    cells.extend(hwss(88, 60));

    // A lone glider crossing the board diagonally from the top-left.
    cells.extend(glider(3, 40));

    // More still lifes and oscillators filling the bottom half.
    cells.extend(block(3, 78));
    cells.extend(tub(10, 78));
    cells.extend(boat(18, 78));
    cells.extend(beehive(25, 78));
    cells.extend(loaf(33, 78));

    cells.extend(blinker(45, 80));
    cells.extend(toad(52, 80));
    cells.extend(beacon(60, 80));

    cells
}
