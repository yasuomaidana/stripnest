//! Integer predicates on points in a common non-negative i64 box.

use super::Point;
use crate::{InvalidInput, PackError};

type Triangle = [Point; 3];

#[derive(Clone)]
pub(super) struct Shape {
    pub vertices: Vec<Point>,
    pub width: i64,
    pub height: i64,
    triangles: Vec<Triangle>,
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

// Differences fit i64 after normalization. Two products fit signed i128.
fn cross(a: Point, b: Point, c: Point) -> i128 {
    i128::from(b.0 - a.0) * i128::from(c.1 - a.1) - i128::from(b.1 - a.1) * i128::from(c.0 - a.0)
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    let straddles = |p, q, r, s| cross(p, q, r).signum() * cross(p, q, s).signum() <= 0;
    a.0.min(b.0) <= c.0.max(d.0)
        && c.0.min(d.0) <= a.0.max(b.0)
        && a.1.min(b.1) <= c.1.max(d.1)
        && c.1.min(d.1) <= a.1.max(b.1)
        && straddles(a, b, c, d)
        && straddles(c, d, a, b)
}

fn neighbours(v: &[Point], i: usize) -> Triangle {
    [v[(i + v.len() - 1) % v.len()], v[i], v[(i + 1) % v.len()]]
}

impl Shape {
    pub fn new(input: &[Point], index: usize) -> Result<Self, PackError> {
        let invalid = PackError::InvalidInput(InvalidInput::Contour { index });
        if input.len() < 3 {
            return Err(invalid);
        }
        let bounds = |axis: fn(&Point) -> i64| {
            let min = input.iter().map(axis).min().unwrap();
            let max = input.iter().map(axis).max().unwrap();
            Ok((min, max.checked_sub(min).ok_or(PackError::Overflow)?))
        };
        let (x, width) = bounds(|p| p.0)?;
        let (y, height) = bounds(|p| p.1)?;
        let mut vertices: Vec<_> = input.iter().map(|&(a, b)| (a - x, b - y)).collect();
        let n = vertices.len();
        for (i, (a, b)) in edges(&vertices).enumerate() {
            if a == b {
                return Err(invalid);
            }
            for (j, (c, d)) in edges(&vertices).enumerate().skip(i + 2) {
                if !(i == 0 && j == n - 1) && intersects(a, b, c, d) {
                    return Err(invalid);
                }
            }
        }
        // Drop straight runs, rejecting backtracking along an adjacent edge.
        for i in (0..n).rev() {
            let [a, b, c] = neighbours(&vertices, i);
            if cross(a, b, c) == 0 {
                if !(a.min(c) < b && b < a.max(c)) {
                    return Err(invalid);
                }
                vertices.remove(i);
            }
        }
        // The lexicographically least vertex is convex.
        let least = (0..vertices.len()).min_by_key(|&i| vertices[i]).unwrap();
        let [a, b, c] = neighbours(&vertices, least);
        if cross(a, b, c) < 0 {
            vertices.reverse()
        }
        let mut ring = vertices.clone();
        let mut triangles = Vec::new();
        while ring.len() > 3 {
            let ear = (0..ring.len())
                .find(|&i| {
                    let t @ [a, b, c] = neighbours(&ring, i);
                    cross(a, b, c) > 0
                        && !ring.iter().any(|&p| {
                            !t.contains(&p) && edges(&t).all(|(u, v)| cross(u, v, p) >= 0)
                        })
                })
                .ok_or(invalid.clone())?;
            triangles.push(neighbours(&ring, ear));
            ring.remove(ear);
        }
        triangles.push([ring[0], ring[1], ring[2]]);
        Ok(Self {
            vertices,
            width,
            height,
            triangles,
        })
    }

    pub fn twice_area(&self) -> i128 {
        self.triangles.iter().map(|&[a, b, c]| cross(a, b, c)).sum()
    }

    pub fn turned(&self) -> Self {
        let turn = |(x, y): Point| (self.height - y, x);
        Self {
            vertices: self.vertices.iter().copied().map(turn).collect(),
            triangles: self.triangles.iter().map(|t| t.map(turn)).collect(),
            width: self.height,
            height: self.width,
        }
    }

    pub fn conflicts(&self, at: Point, other: &Self, there: Point, gap: i64) -> bool {
        let apart = |x: i64, w: i64, y: i64| y - (x + w) >= gap;
        if apart(at.0, self.width, there.0)
            || apart(there.0, other.width, at.0)
            || apart(at.1, self.height, there.1)
            || apart(there.1, other.height, at.1)
        {
            return false;
        }
        let translate = |t: Triangle, (x, y): Point| t.map(|(u, v)| (u + x, v + y));
        self.triangles.iter().any(|&a| {
            let a = translate(a, at);
            other
                .triangles
                .iter()
                .any(|&b| overlaps(a, translate(b, there), gap))
        })
    }
}

// Counterclockwise triangles. On each directed edge the interior lies left.
// For a square clearance, also test the square's own separating axes.
fn overlaps(a: Triangle, b: Triangle, gap: i64) -> bool {
    let separated = |t: &Triangle, u: &Triangle| {
        edges(t).any(|(p, q)| {
            let norm = i128::from((p.0 - q.0).abs()) + i128::from((p.1 - q.1).abs());
            u.iter().all(|&r| cross(p, q, r) <= -i128::from(gap) * norm)
        })
    };
    if gap > 0 {
        for axis in [0, 1] {
            let coord = |p: Point| if axis == 0 { p.0 } else { p.1 };
            let x = a.map(coord);
            let y = b.map(coord);
            if x.iter().min().unwrap() - y.iter().max().unwrap() >= gap
                || y.iter().min().unwrap() - x.iter().max().unwrap() >= gap
            {
                return false;
            }
        }
    }
    !separated(&a, &b) && !separated(&b, &a)
}
