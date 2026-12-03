#[derive(Clone, Copy, Debug)]
pub struct Pos(pub usize, pub usize);

#[derive(Clone, Copy, Debug)]
pub struct Len(pub usize);

#[derive(Clone, Copy, Debug)]
pub struct Square(pub Pos, pub Len);
