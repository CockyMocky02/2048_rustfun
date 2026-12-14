use super::CellValue;

use super::line::LineMut;

pub(super) fn apply_move(line: &mut impl LineMut) -> (bool,u32) {
    let mut something_changed = false;
    let mut write = 0;
    let mut score_gain: u32 = 0;

    for read in 1..line.len() {
        if line[read] == 0 {
            continue;
        }
        // Read has a value, and write is empty, swap!
        if line[write] == 0 {
            // read is nonzero, so swap
            line.swap(write, read);
            something_changed = true;
            continue;
        }
        // Read has a value, write has a value and they are equal!
        if line[write] == line[read] {
            // Write is always smaller than read here!
            line[write] += 1;
            line[read] = 0;
            something_changed = true;
            score_gain += 1u32<<(line[write]);
            write += 1;
            continue;
        }
        // Both have values, not equal (if is optional)
        if line[write] != line[read] {
            write += 1;
            if line[write] == 0 {
                // read is nonzero, so swap
                line.swap(write, read);
                something_changed = true;
            }
            continue;
        }
    }

    (something_changed,score_gain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_move() {
        let cases = [
            // (input, expected output, expected change)
            ([1, 1, 0, 0], [2, 0, 0, 0], true),
            ([0, 1, 1, 0], [2, 0, 0, 0], true),
            ([1, 0, 2, 0], [1, 2, 0, 0], true),
            ([1, 1, 1, 1], [2, 2, 0, 0], true),
            ([1, 1, 2, 0], [2, 2, 0, 0], true),
            ([1, 2, 3, 4], [1, 2, 3, 4], false),
            ([0, 0, 0, 0], [0, 0, 0, 0], false),
            ([1, 2, 0, 2], [1, 3, 0, 0], true),
            ([1, 0, 2, 2], [1, 3, 0, 0], true),
            ([1, 1, 1, 1], [2, 2, 0, 0], true),
        ];

        for (input, expected, expected_changed) in cases {
            let mut line = input;

            let changed = apply_move(&mut line).0;

            assert_eq!(line, expected, "Input: {:?}", input);
            assert_eq!(changed, expected_changed, "Input: {:?}", input);
        }
    }
}
