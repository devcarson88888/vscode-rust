// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/numbers.ts (VS Code 1.150).
// `Math.random` is injected because the core crate owns no host environment.

use super::errors::VsError;

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

/// Formats a token count for compact display (e.g. `128K`, `1M`, `1.5M`).
pub fn format_token_count(count: f64) -> String {
    if count >= 1_000_000.0 {
        let value = count / 1_000_000.0;
        let floored = (value * 10.0).floor() / 10.0;
        if (floored % 1.0) == 0.0 {
            format!("{}M", floored as i64)
        } else {
            format!("{:.1}M", floored)
        }
    } else if count > 900_000.0 {
        "1M".to_string()
    } else if count >= 1_000.0 {
        format!("{}K", (count / 1_000.0).round() as i64)
    } else {
        format!("{}", count as i64)
    }
}

pub fn rot(index: i64, modulo: i64) -> i64 {
    (modulo + (index % modulo)) % modulo
}

pub struct Counter {
    next: i64,
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

impl Counter {
    pub fn new() -> Self {
        Self { next: 0 }
    }

    pub fn get_next(&mut self) -> i64 {
        let result = self.next;
        self.next += 1;
        result
    }
}

pub struct MovingAverage {
    n: f64,
    value: f64,
}

impl Default for MovingAverage {
    fn default() -> Self {
        Self::new()
    }
}

impl MovingAverage {
    pub fn new() -> Self {
        Self { n: 1.0, value: 0.0 }
    }

    pub fn update(&mut self, value: f64) -> f64 {
        self.value = self.value + (value - self.value) / self.n;
        self.n += 1.0;
        self.value
    }

    pub fn get_value(&self) -> f64 {
        self.value
    }
}

pub struct SlidingWindowAverage {
    values: Vec<f64>,
    index: usize,
    sum: f64,
    n: usize,
    value: f64,
}

impl SlidingWindowAverage {
    pub fn new(size: usize) -> Self {
        Self {
            values: vec![0.0; size],
            index: 0,
            sum: 0.0,
            n: 0,
            value: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) -> f64 {
        if self.values.is_empty() {
            self.value = 0.0;
            return self.value;
        }
        let old_value = self.values[self.index];
        self.values[self.index] = value;
        self.index = (self.index + 1) % self.values.len();
        self.sum -= old_value;
        self.sum += value;
        if self.n < self.values.len() {
            self.n += 1;
        }
        self.value = self.sum / self.n as f64;
        self.value
    }

    pub fn get_value(&self) -> f64 {
        self.value
    }
}

/// Returns whether the point is within the triangle formed by the three points.
pub fn is_point_within_triangle(
    x: f64, y: f64,
    ax: f64, ay: f64,
    bx: f64, by: f64,
    cx: f64, cy: f64,
) -> bool {
    let v0x = cx - ax;
    let v0y = cy - ay;
    let v1x = bx - ax;
    let v1y = by - ay;
    let v2x = x - ax;
    let v2y = y - ay;

    let dot00 = v0x * v0x + v0y * v0y;
    let dot01 = v0x * v1x + v0y * v1y;
    let dot02 = v0x * v2x + v0y * v2y;
    let dot11 = v1x * v1x + v1y * v1y;
    let dot12 = v1x * v2x + v1y * v2y;

    let inv_denom = 1.0 / (dot00 * dot11 - dot01 * dot01);
    let u = (dot11 * dot02 - dot01 * dot12) * inv_denom;
    let v = (dot00 * dot12 - dot01 * dot02) * inv_denom;

    u >= 0.0 && v >= 0.0 && u + v < 1.0
}

pub fn random_chance(p: f64, random: impl Fn() -> f64) -> Result<bool, VsError> {
    if !(0.0..=1.0).contains(&p) {
        return Err(VsError::new("p must be between 0 and 1"));
    }
    Ok(random() < p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        assert_eq!(clamp(5.0, 0.0, 3.0), 3.0);
        assert_eq!(rot(5, 3), 2);
        assert_eq!(format_token_count(128_000.0), "128K");
        assert_eq!(format_token_count(1_500_000.0), "1.5M");
    }

    #[test]
    fn averages() {
        let mut counter = Counter::new();
        assert_eq!(counter.get_next(), 0);
        assert_eq!(counter.get_next(), 1);

        let mut average = MovingAverage::new();
        assert_eq!(average.update(2.0), 2.0);
        assert_eq!(average.update(4.0), 3.0);

        let mut window = SlidingWindowAverage::new(2);
        assert_eq!(window.update(2.0), 2.0);
        assert_eq!(window.update(4.0), 3.0);
        assert_eq!(window.update(6.0), 5.0);
    }

    #[test]
    fn triangle_and_chance() {
        assert!(is_point_within_triangle(0.25, 0.25, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0));
        assert!(!is_point_within_triangle(2.0, 2.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0));
        assert!(random_chance(0.5, || 0.1).unwrap());
        assert!(random_chance(1.5, || 0.1).is_err());
    }
}
