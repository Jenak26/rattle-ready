// Ordinary Rust that the Rust dialect accepts. Expected: no findings.
// Costs: arithmetic 2 (a + b, i += 1), division 1, indexing 1, slicing 1, casts 1, unsafe blocks 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Point { x: i32, y: i32 }

#[derive(Debug)]
struct Inventory { items: Vec<u32> }

impl Drop for Inventory {
    fn drop(&mut self) {}
}

#[derive(Debug, Clone)]
enum Shape { Circle(u32), Square(u32) }

#[repr(C)]
#[derive(Clone, Copy)]
struct Pixel { r: u8, g: u8, b: u8 }

#[rustfmt::skip]
fn sum(a: u32, b: u32) -> u32 { a + b }

#[inline]
#[must_use]
fn average(v: &[u32]) -> u32 {
    let mut i = 0;
    i += 1;
    let total: u32 = v[0];
    let rest = &v[1..];
    let _ = (i, rest);
    total / v.len() as u32
}

fn main() {
    let _ = (Point::default(), Shape::Circle(1), Pixel { r: 1, g: 2, b: 3 }, sum(1, 2), average(&[1, 2]));
}

#[cfg(test)]
mod tests {
    #[test]
    fn works() { let _ = std::process::Command::new("ls"); }
}
