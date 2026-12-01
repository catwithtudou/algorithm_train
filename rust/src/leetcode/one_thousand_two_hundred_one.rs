pub struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(mut a: i64, mut b: i64) -> i64 {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        }

        fn lcm(a: i64, b: i64) -> i64 {
            a / gcd(a, b) * b
        }

        let (n, a, b, c) = (i64::from(n), i64::from(a), i64::from(b), i64::from(c));
        let lcm_ab = lcm(a, b);
        let lcm_ac = lcm(a, c);
        let lcm_bc = lcm(b, c);
        let lcm_abc = lcm(lcm_ab, c);

        let mut left = 0;
        let mut right = (a.min(b).min(c) * n).min(2_000_000_000);

        while left < right {
            let mid = left + (right - left) / 2;
            let count = mid / a + mid / b + mid / c
                - mid / lcm_ab
                - mid / lcm_ac
                - mid / lcm_bc
                + mid / lcm_abc;
            if count >= n {
                right = mid;
            } else {
                left = mid + 1;
            }
        }

        left as i32
    }
}