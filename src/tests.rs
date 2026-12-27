// Copyright © 2023-2026 Andrea Corbellini and contributors
// SPDX-License-Identifier: BSD-3-Clause

#![cfg(test)]

macro_rules! assert_add_mod_eq {
    ( $expected:expr , crate :: add_mod ( $x:expr , $y:expr , $m:expr ) ) => {
        let x = $x;
        let y = $y;
        let m = $m;
        let expected = $expected;
        let result = crate::add_mod(x, y, m);
        assert_eq!(
            result, expected,
            "add_mod({x}, {y}, {m}) returned {result}; expected: {expected}"
        );
    };
}

#[test]
fn add_mod() {
    assert_eq!(0, crate::add_mod(0, 0, 1));
    assert_eq!(0, crate::add_mod(0, 1, 1));
    assert_eq!(0, crate::add_mod(1, 0, 1));
    assert_eq!(0, crate::add_mod(1, 1, 1));

    assert_eq!(0, crate::add_mod(0, 0, 2));
    assert_eq!(1, crate::add_mod(0, 1, 2));
    assert_eq!(0, crate::add_mod(0, 2, 2));
    assert_eq!(1, crate::add_mod(1, 0, 2));
    assert_eq!(0, crate::add_mod(1, 1, 2));
    assert_eq!(1, crate::add_mod(1, 2, 2));
    assert_eq!(0, crate::add_mod(2, 0, 2));
    assert_eq!(1, crate::add_mod(2, 1, 2));
    assert_eq!(0, crate::add_mod(2, 2, 2));

    for m in [
        3,
        4,
        5,
        6,
        7,
        8,
        usize::MAX >> 1,
        (usize::MAX >> 1) + 1,
        usize::MAX - 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        assert_add_mod_eq!(0, crate::add_mod(0, 0, m));
        assert_add_mod_eq!(0, crate::add_mod(0, m, m));
        assert_add_mod_eq!(0, crate::add_mod(m, 0, m));
        assert_add_mod_eq!(0, crate::add_mod(m, m, m));

        assert_add_mod_eq!(1, crate::add_mod(1, m, m));
        assert_add_mod_eq!(2, crate::add_mod(2, m, m));
        assert_add_mod_eq!(m - 2, crate::add_mod(m - 2, m, m));
        assert_add_mod_eq!(m - 1, crate::add_mod(m - 1, m, m));
    }

    // Exhaustive verification for small moduli including non-powers-of-two.
    for m in 1..=32usize {
        for x in 0..=m {
            for y in 0..=m {
                let expected = ((x as u128 + y as u128) % (m as u128)) as usize;
                assert_add_mod_eq!(expected, crate::add_mod(x, y, m));
            }
        }
    }

    // Boundary combinations for non-power-of-two and near-usize::MAX moduli.
    for m in [
        100usize,
        1000,
        1024,
        usize::MAX >> 1,
        (usize::MAX >> 1) + 1,
        usize::MAX - 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        let edges = [0, 1, 2, m / 2, m - 2, m - 1, m];
        for &x in &edges {
            for &y in &edges {
                let expected = ((x as u128 + y as u128) % (m as u128)) as usize;
                assert_add_mod_eq!(expected, crate::add_mod(x, y, m));
            }
        }
    }
}

#[test]
fn sub_mod() {
    for m in 1..=32usize {
        for x in 0..=m {
            for y in 0..=m {
                let expected = ((x as u128 + m as u128 - y as u128) % (m as u128)) as usize;
                let result = crate::sub_mod(x, y, m);
                assert_eq!(
                    result, expected,
                    "sub_mod({x}, {y}, {m}) returned {result}; expected: {expected}"
                );
            }
        }
    }

    for m in [
        100usize,
        1000,
        1024,
        usize::MAX >> 1,
        (usize::MAX >> 1) + 1,
        usize::MAX - 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        let edges = [0, 1, 2, m / 2, m - 2, m - 1, m];
        for &x in &edges {
            for &y in &edges {
                let expected = ((x as u128 + m as u128 - y as u128) % (m as u128)) as usize;
                let result = crate::sub_mod(x, y, m);
                assert_eq!(
                    result, expected,
                    "sub_mod({x}, {y}, {m}) returned {result}; expected: {expected}"
                );
            }
        }
    }
}

fn check_wraparound_parity(buf: &mut crate::CircularBuffer<u32>) {
    let n = buf.capacity();
    assert!(n > 0);

    // Push back across multiple full wraparound cycles and verify front/back/get/as_slices.
    for i in 0..(n * 3 + 5) {
        let val = i as u32;
        let expected_evicted = if i >= n { Some((i - n) as u32) } else { None };
        assert_eq!(buf.push_back(val), expected_evicted);

        let expected_len = core::cmp::min(i + 1, n);
        let first = (i + 1 - expected_len) as u32;
        assert_eq!(buf.len(), expected_len);
        assert_eq!(buf.front(), Some(&first));
        assert_eq!(buf.back(), Some(&val));
        assert_eq!(buf.get(0), Some(&first));
        assert_eq!(buf.get(expected_len - 1), Some(&val));
        if expected_len > 2 {
            let mid = expected_len / 2;
            assert_eq!(buf.get(mid), Some(&(first + mid as u32)));
        }

        let (s1, s2) = buf.as_slices();
        assert_eq!(s1.len() + s2.len(), expected_len);
        for (idx, &v) in s1.iter().chain(s2.iter()).enumerate() {
            assert_eq!(v, first + idx as u32);
        }
    }

    // Pop half from front, push_front across wraparound, then pop_back everything.
    let pop_cnt = n / 2;
    let base_before_pop = *buf.front().unwrap();
    for k in 0..pop_cnt {
        assert_eq!(buf.pop_front(), Some(base_before_pop + k as u32));
    }

    for k in 0..(n * 2 + 3) {
        let v = 100_000 + k as u32;
        let prev_back = if buf.is_full() {
            buf.back().copied()
        } else {
            None
        };
        assert_eq!(buf.push_front(v), prev_back);
        assert_eq!(buf.front(), Some(&v));
    }

    let expected_front = 100_000 + (n * 2 + 2) as u32;
    assert_eq!(buf.len(), n);
    for idx in 0..n {
        assert_eq!(buf.get(idx), Some(&(expected_front - idx as u32)));
    }
    for idx in (0..n).rev() {
        assert_eq!(buf.pop_back(), Some(expected_front - idx as u32));
    }
    assert!(buf.is_empty());

    // Bulk extend_from_slice across wraparound boundaries and exact-capacity fill.
    let chunk_a = [10u32, 20, 30, 40, 50];
    let chunk_b = [60u32, 70, 80];
    buf.extend_from_slice(&chunk_a);
    let expected_a_start = chunk_a.len().saturating_sub(n);
    assert_eq!(buf, chunk_a[expected_a_start..]);

    // Advance start so subsequent extend wraps around physical end.
    let _ = buf.pop_front();
    buf.extend_from_slice(&chunk_b);
    let mut combined = [0u32; 8];
    let mut len = 0usize;
    let rem_a = if chunk_a.len() > expected_a_start {
        &chunk_a[expected_a_start + 1..]
    } else {
        &[]
    };
    for &x in rem_a.iter().chain(chunk_b.iter()) {
        combined[len] = x;
        len += 1;
    }
    let expected_start = len.saturating_sub(n);
    assert_eq!(buf, combined[expected_start..len]);

    // Drain front and back boundary fast paths.
    if buf.len() >= 2 {
        let prev_len = buf.len();
        let expected_first = *buf.get(0).unwrap();
        let mut drained = buf.drain(..1);
        assert_eq!(drained.next(), Some(expected_first));
        assert_eq!(drained.next(), None);
        drop(drained);
        assert_eq!(buf.len(), prev_len - 1);

        let expected_last = *buf.back().unwrap();
        let new_len = buf.len();
        let mut drained_back = buf.drain(new_len - 1..);
        assert_eq!(drained_back.next(), Some(expected_last));
        assert_eq!(drained_back.next(), None);
        drop(drained_back);
        assert_eq!(buf.len(), new_len - 1);
    }
}

#[test]
fn wraparound_parity_fixed() {
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 1>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 2>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 3>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 7>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 16>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 100>::new());
    check_wraparound_parity(&mut crate::FixedCircularBuffer::<u32, 1000>::new());
}

#[cfg(feature = "alloc")]
#[test]
fn wraparound_parity_heap() {
    for cap in [1, 2, 3, 7, 16, 100, 1000] {
        let mut buf = crate::HeapCircularBuffer::<u32>::with_capacity(cap);
        check_wraparound_parity(&mut buf);
    }
}

#[cfg(feature = "std")]
#[test]
fn io_bulk_wraparound_parity() {
    use std::io::BufRead;
    use std::io::Read;
    use std::io::Write;

    for cap in [1, 2, 3, 7, 16, 100, 1000] {
        let mut buf = crate::HeapCircularBuffer::<u8>::with_capacity(cap);
        let mut model = std::collections::VecDeque::<u8>::new();

        for round in 0..20usize {
            let chunk: Vec<u8> = (0..((round * 13) % (cap * 2 + 1)))
                .map(|i| ((round * 31 + i * 7) & 0xff) as u8)
                .collect();
            assert_eq!(buf.write(&chunk).unwrap(), chunk.len());
            for &b in &chunk {
                if model.len() == cap {
                    model.pop_front();
                }
                model.push_back(b);
            }
            assert_eq!(buf.to_vec(), model.iter().copied().collect::<Vec<u8>>());

            let read_len = (round * 5 + 1) % (cap + 2);
            let mut actual_out = vec![0u8; read_len];
            let n_read = buf.read(&mut actual_out).unwrap();
            let mut expected_out = Vec::new();
            for _ in 0..read_len {
                if let Some(b) = model.pop_front() {
                    expected_out.push(b);
                }
            }
            assert_eq!(&actual_out[..n_read], &expected_out[..]);
            assert_eq!(buf.to_vec(), model.iter().copied().collect::<Vec<u8>>());

            let avail = buf.fill_buf().unwrap().len();
            let consume_n = avail / 2;
            buf.consume(consume_n);
            for _ in 0..consume_n {
                model.pop_front();
            }
            assert_eq!(buf.to_vec(), model.iter().copied().collect::<Vec<u8>>());
        }
    }
}
