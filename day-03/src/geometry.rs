use cpl::geometry;

pub type Diff = geometry::Diff<2>;
pub type Pos = geometry::Pos<2>;

pub const ORIGIN: Pos = geometry::ORIGIN_2D;

#[derive(Clone, Copy, Debug)]
pub struct Len(pub usize);

#[derive(Clone, Copy, Debug)]
pub struct Square(pub Pos, pub Len);

#[expect(dead_code, reason = "no need to remove them")]
#[derive(Clone, Copy, Debug)]
pub struct RotSquare(pub Pos, pub Diff);
