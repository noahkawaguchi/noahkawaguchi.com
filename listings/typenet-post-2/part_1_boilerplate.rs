use std::{fmt::Debug, marker::PhantomData, num::Wrapping, ops::Sub};

trait Direction: Debug + Clone + Copy + PartialEq + Eq {
    type Rev: Direction;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct In;

impl Direction for In {
    type Rev = Out;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Out;

impl Direction for Out {
    type Rev = In;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SeqPoint<D: Direction> {
    wrapping: Wrapping<u32>,
    phantom: PhantomData<D>,
}

impl<D: Direction> SeqPoint<D> {
    const fn new(primitive: u32) -> Self {
        Self { wrapping: Wrapping(primitive), phantom: PhantomData }
    }

    fn precedes(self, other: Self) -> bool { (self - other).wrapping.0 < 0 }

    fn precedes_or_eq(self, other: Self) -> bool {
        self == other || self.precedes(other)
    }
}

impl<D: Direction> Sub for SeqPoint<D> {
    type Output = SeqOffset<D>;

    fn sub(self, rhs: Self) -> Self::Output {
        SeqOffset::new((self.wrapping - rhs.wrapping).0.cast_signed())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SeqOffset<D: Direction> {
    wrapping: Wrapping<i32>,
    phantom: PhantomData<D>,
}

impl<D: Direction> SeqOffset<D> {
    fn new(primitive: i32) -> Self {
        Self { wrapping: Wrapping(primitive), phantom: PhantomData }
    }
}
