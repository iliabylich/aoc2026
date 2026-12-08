fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input, true));
}

// iteration N on seed SEED
//
// we have a string that is a concat of batches of length <LENGTH>
//   SEED <1> <2> <3> <4> ... <N>
// and and the end we take some bytes from it at [start, end]
//
// to find Ith byte we need to
// 1. find a batch that it belongs
// 2. and the offset inside it
//
// batchno is (roughly) a solition of X in equation `X * (X + 1) / 2 + len(seed) = I`
// this batch:
//   + starts at `len(seed) + sum(1..(batcnno - 1))`
//   + ends at `len(seed) + sum(1..batchno)`
//
// offset = `I - start`
//
// then Ith byte is equal to what it's been
// copied from, in reverse order
//
// for a batchno = 7 and an offset 5
//   <a> <b> <c> <d> <e> <f> <g>
//                   ^^^
// we can say that this 5th byte was copied from a previos generation
//   SEED <1> <2> <3> <4> <5> <6>
//        ^ start (7)
//                 ^ end (14)
// and so it's equal to 7 + (7 - 5)
//
// or in general Ith item that is "offset"th item of N=batchno is equal to item at
//   `batchno + (batchno - offset)`

fn batchno_bounds(
    seedlen: usize,
    batchno: usize,
    unwind_sequence_for_checking: Option<&[(usize, u64)]>,
) -> (usize, usize) {
    let (start, end) = if batchno == 0 {
        (0, seedlen)
    } else {
        let start = seedlen + ((1 + batchno - 1) * (batchno - 1)) / 2;
        let end = seedlen + ((1 + batchno) * (batchno)) / 2;
        (start, end)
    };

    if let Some(unwind_sequence_for_checking) = unwind_sequence_for_checking {
        let calculated_batch = &unwind_sequence_for_checking[start..end];
        let actual_batch = unwind_sequence_for_checking
            .iter()
            .filter(|(_idx, generation)| *generation as usize == batchno)
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(calculated_batch, actual_batch);
    }

    (start, end)
}

fn restore(
    seedlen: usize,
    i: usize,
    unwind_sequence_for_checking: Option<&[(usize, u64)]>,
) -> usize {
    if i < seedlen {
        return i;
    }

    let batchno = {
        // X * (X + 1) / 2 + len(seed) = I
        // 1/2 * x^2 + 1/2 * x + (len(seed) - I) = 0
        let a = 0.5;
        let b = 0.5;
        let c = seedlen as f64 - i as f64;
        let discriminant = b * b - 4.0 * a * c;
        assert!(discriminant != 0.0);

        let x1 = (-b + discriminant.sqrt()) / (2.0 * a);
        let x2 = (-b - discriminant.sqrt()) / (2.0 * a);
        println!("x1={x1} x2={x2}");
        let x = if x1 > x2 {
            assert!(x2 < 0.0);
            x1
        } else {
            assert!(x1 < 0.0);
            x2
        };
        let x = x.ceil();
        assert!(x.is_finite());
        assert!(!x.is_nan());
        assert!(x >= 0.0);
        x as usize
    };
    println!("batchno={batchno}");

    let batchno = {
        fn is_covered_by(
            i: usize,
            batchno: usize,
            seedlen: usize,
            unwind_sequence_for_checking: Option<&[(usize, u64)]>,
        ) -> bool {
            let (start, end) = batchno_bounds(seedlen, batchno, unwind_sequence_for_checking);
            let good = start <= i && i < end;
            println!("testing batchno={batchno} start={start} end={end} i={i} -- {good}");
            good
        }

        if is_covered_by(i, batchno, seedlen, unwind_sequence_for_checking) {
            batchno
        } else if batchno > 0
            && is_covered_by(i, batchno - 1, seedlen, unwind_sequence_for_checking)
        {
            batchno - 1
        } else if is_covered_by(i, batchno + 1, seedlen, unwind_sequence_for_checking) {
            batchno + 1
        } else {
            panic!(
                "{i} isn't covered by {} or {} or {}",
                batchno - 1,
                batchno,
                batchno + 1
            );
        }
    };

    println!("batchno={batchno}");
    if let Some(unwind_sequence_for_checking) = unwind_sequence_for_checking {
        assert_eq!(batchno as u64, unwind_sequence_for_checking[i].1);
    }

    let batch_start = seedlen + ((1 + batchno - 1) * (batchno - 1)) / 2;
    let batch_end = seedlen + ((1 + batchno) * (batchno)) / 2;
    println!("batch start..end={:?}", batch_start..batch_end);

    if let Some(unwind_sequence_for_checking) = unwind_sequence_for_checking {
        let calculated_batch = &unwind_sequence_for_checking[batch_start..batch_end];
        let actual_batch = unwind_sequence_for_checking
            .iter()
            .filter(|(_idx, generation)| *generation as usize == batchno)
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(calculated_batch, actual_batch);
        println!("{calculated_batch:?}");
    }

    let offset = i - batch_start;
    println!("offset={offset}");
    if let Some(unwind_sequence_for_checking) = unwind_sequence_for_checking {
        println!(
            "item={:?}",
            unwind_sequence_for_checking[batch_start + offset]
        );
    }

    batchno + (batchno - offset) - 2
}

#[test]
fn test_restore() {
    let seedlen = 7;
    let unwind_sequence = generate_unwind_sequence(1_000, seedlen);
    assert_eq!(unwind_sequence.len(), 1_042);
    println!("{unwind_sequence:?}");

    for sampleidx in 0usize..1_042usize {
        println!("=======================");
        println!("idx={sampleidx}");
        let valid = unwind_sequence[sampleidx];
        println!("valid: {valid:?}");
        let (valid, _gen) = valid;

        let restored = restore(seedlen, sampleidx, Some(&unwind_sequence));
        println!("restored: {restored}");
        assert_eq!(valid, restored);

        let restored = restore(seedlen, sampleidx, None);
        println!("restored: {restored}");
        assert_eq!(valid, restored);
    }
}

#[cfg(test)]
fn generate_unwind_sequence(len: usize, seedlen: usize) -> Vec<(usize, u64)> {
    let mut buf = vec![];
    buf.extend((0..seedlen).into_iter().zip(std::iter::repeat(0u64)));

    for n in 1usize.. {
        if buf.len() >= len {
            break;
        }

        let start = n - 1;
        let end = start + n;
        let mut copy = (start..end)
            .into_iter()
            .zip(std::iter::repeat(n as u64))
            .collect::<Vec<_>>();
        copy.reverse();

        buf.extend_from_slice(&copy);
    }
    buf
}

fn restore_recursively(seedlen: usize, i: usize) -> usize {
    println!("Restoring i={i} seedlen={seedlen}");
    if i < seedlen {
        i
    } else {
        let prev = restore(seedlen, i, None);
        restore_recursively(seedlen, prev)
    }
}

fn solve(input: &str, add_gazillion: bool) -> String {
    let [seed, pstart, plen] = input
        .trim()
        .lines()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let seed = seed.strip_prefix("Seed: ").unwrap().as_bytes();
    let mut pstart = pstart
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let plen = plen
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();

    if add_gazillion {
        pstart = pstart + 100000000000000;
    }

    let start = pstart - 1;
    let end = start + plen;

    let mut out = vec![];
    for i in start..end {
        let idx_in_seed = restore_recursively(seed.len(), i);
        out.push(seed[idx_in_seed]);
    }
    std::str::from_utf8(&out).unwrap().to_string()
}

#[test]
fn test1() {
    assert_eq!(
        solve(
            "
            Seed: abcde
            Password start: 60
            Password length: 8
            ",
            true
        ),
        "edebcaac"
    )
}

#[test]
fn test_long1() {
    assert_eq!(
        solve(
            "
            Seed: abcde
            Password start: 1000
            Password length: 8
            ",
            true
        ),
        "cebcaacc"
    )
}

#[test]
fn test_long2() {
    assert_eq!(
        solve(
            "
            Seed: abcdefg
            Password start: 1000
            Password length: 8
            ",
            true
        ),
        "gebcagfc"
    )
}
