//! What towns look like in each part of the world. Colours, heights and shares are
//! authored by eye for the map, not measured.

/// Part of the world a town belongs to, by how its streets and houses look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Nordic,
    BritishIsles,
    WestEurope,
    Mediterranean,
    EastEurope,
    Russia,
    CentralAsia,
    NorthAmerica,
    LatinAmerica,
    Africa,
    MiddleEast,
    SouthAsia,
    SoutheastAsia,
    China,
    Japan,
    Oceania,
}
/// How the streets run.
#[derive(Clone, Copy, PartialEq)]
pub enum Streets {
    /// Rings and spokes round an old centre.
    Rings,
    /// Straight streets at right angles.
    Grid,
    /// Crooked lanes that grew by themselves.
    Lanes,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Roof {
    Steep,
    Tiled,
    Mansard,
    /// Low sheets of metal.
    Sheet,
    Flat,
}
/// What stands on a block.
#[derive(Clone, Copy, PartialEq)]
pub enum Fill {
    /// Joined houses round a yard.
    Closed,
    /// Rows of narrow houses with gardens behind.
    Terrace,
    /// Long blocks of flats in rows.
    Slabs,
    /// Houses in gardens.
    Villas,
    /// Small houses wall to wall.
    Packed,
    /// Flats standing apart, higher than their neighbours.
    Points,
}
/// Where the tall buildings are.
#[derive(Clone, Copy, PartialEq)]
pub enum Skyline {
    /// One steep cluster in the middle.
    Core,
    /// Several clusters all over town.
    Many,
    /// A business quarter outside the old town.
    Outside,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Tree {
    Leaf,
    Fir,
    Cypress,
    Palm,
}
pub struct Look {
    pub streets: Streets,
    /// Length and depth of a block, and the width of a street, in plots.
    pub block: (f32, f32),
    pub street: f32,
    pub walls: &'static [u32],
    pub roofs: &'static [u32],
    pub roof: Roof,
    /// Height of ordinary houses at the edge and in the middle.
    pub height: (f32, f32),
    /// Blocks near the middle, and out at the edge.
    pub inner: &'static [Fill],
    pub outer: &'static [Fill],
    pub skyline: Skyline,
    /// Height of the tallest tower in the largest town, and the share made of glass.
    pub peak: f32,
    pub glass: f32,
    pub tree: Tree,
    /// Share of blocks that are parks, and how leafy streets and yards are.
    pub park: f32,
    pub leaf: f32,
    /// Leaves, open ground and paving.
    pub green: u32,
    pub land: u32,
    pub paving: u32,
}

use Fill::*;
impl Style {
    #[cfg(test)]
    pub const ALL: [Self; 16] = [
        Self::Nordic,
        Self::BritishIsles,
        Self::WestEurope,
        Self::Mediterranean,
        Self::EastEurope,
        Self::Russia,
        Self::CentralAsia,
        Self::NorthAmerica,
        Self::LatinAmerica,
        Self::Africa,
        Self::MiddleEast,
        Self::SouthAsia,
        Self::SoutheastAsia,
        Self::China,
        Self::Japan,
        Self::Oceania,
    ];
    pub fn look(self) -> &'static Look {
        match self {
            Self::Nordic => &NORDIC,
            Self::BritishIsles => &BRITISH_ISLES,
            Self::WestEurope => &WEST_EUROPE,
            Self::Mediterranean => &MEDITERRANEAN,
            Self::EastEurope => &EAST_EUROPE,
            Self::Russia => &RUSSIA,
            Self::CentralAsia => &CENTRAL_ASIA,
            Self::NorthAmerica => &NORTH_AMERICA,
            Self::LatinAmerica => &LATIN_AMERICA,
            Self::Africa => &AFRICA,
            Self::MiddleEast => &MIDDLE_EAST,
            Self::SouthAsia => &SOUTH_ASIA,
            Self::SoutheastAsia => &SOUTHEAST_ASIA,
            Self::China => &CHINA,
            Self::Japan => &JAPAN,
            Self::Oceania => &OCEANIA,
        }
    }
}
/// Painted fronts under steep dark roofs, among firs.
static NORDIC: Look = Look {
    streets: Streets::Rings,
    block: (3.2, 2.7),
    street: 0.62,
    walls: &[0xa8483a, 0xd9a441, 0xe9e2d3, 0xcf8a4e, 0xdcd3bd, 0xb8604a],
    roofs: &[0x4a4d52, 0x5a5552, 0x3f4549, 0x7c4a3c],
    roof: Roof::Steep,
    height: (0.7, 1.5),
    inner: &[Closed, Closed, Closed, Terrace],
    outer: &[Villas, Villas, Slabs],
    skyline: Skyline::Outside,
    peak: 4.0,
    glass: 0.5,
    tree: Tree::Fir,
    park: 0.13,
    leaf: 0.8,
    green: 0x3d5c40,
    land: 0x5f6e4c,
    paving: 0x8f8c85,
};
/// Brick terraces under slate, with gardens behind.
static BRITISH_ISLES: Look = Look {
    streets: Streets::Rings,
    block: (3.8, 2.3),
    street: 0.6,
    walls: &[0xa5644a, 0x94553f, 0xb57a5a, 0xc9b594, 0x8a5a48, 0xd8cfbd],
    roofs: &[0x575b63, 0x4f535b, 0x646469, 0x7a5347],
    roof: Roof::Steep,
    height: (0.8, 1.55),
    inner: &[Closed, Closed, Terrace],
    outer: &[Terrace, Terrace, Villas],
    skyline: Skyline::Outside,
    peak: 7.0,
    glass: 0.7,
    tree: Tree::Leaf,
    park: 0.12,
    leaf: 0.6,
    green: 0x4c7040,
    land: 0x66754a,
    paving: 0x8b8880,
};
/// Pale stone blocks under zinc and tile, on boulevards.
static WEST_EUROPE: Look = Look {
    streets: Streets::Rings,
    block: (3.3, 2.9),
    street: 0.62,
    walls: &[0xe3d6ba, 0xd9c9a8, 0xeadfca, 0xd2c0a0, 0xe0cdb0],
    roofs: &[0x6b7680, 0x5e6973, 0x77818a, 0x9b5a43, 0x8a5140],
    roof: Roof::Mansard,
    height: (0.85, 1.75),
    inner: &[Closed],
    outer: &[Closed, Villas, Villas, Slabs],
    skyline: Skyline::Outside,
    peak: 7.0,
    glass: 0.75,
    tree: Tree::Leaf,
    park: 0.09,
    leaf: 0.55,
    green: 0x4f7341,
    land: 0x6c774d,
    paving: 0x9b968a,
};
/// Terracotta over white, ochre and rose, close together.
static MEDITERRANEAN: Look = Look {
    streets: Streets::Lanes,
    block: (2.7, 2.4),
    street: 0.42,
    walls: &[0xf0e4cd, 0xe8c892, 0xe2ae85, 0xf5eee0, 0xdfa27c, 0xe9d3a6],
    roofs: &[0xc4694a, 0xb95f41, 0xcf7a57, 0xb8694d, 0xc97250],
    roof: Roof::Tiled,
    height: (0.75, 1.55),
    inner: &[Closed, Closed, Packed],
    outer: &[Packed, Villas, Closed, Points],
    skyline: Skyline::Outside,
    peak: 4.5,
    glass: 0.3,
    tree: Tree::Cypress,
    park: 0.06,
    leaf: 0.45,
    green: 0x51683a,
    land: 0x8a8353,
    paving: 0xb5a88f,
};
/// An old town of tiled roofs inside a belt of concrete estates.
static EAST_EUROPE: Look = Look {
    streets: Streets::Rings,
    block: (3.3, 2.9),
    street: 0.66,
    walls: &[0xe2cf9f, 0xd8b98c, 0xe6ddc9, 0xcfc4ae, 0xd9a988, 0xc3cbb4],
    roofs: &[0xa9553f, 0x9b4d3a, 0xb0634a, 0x7b6a5f],
    roof: Roof::Tiled,
    height: (0.8, 1.45),
    inner: &[Closed, Closed, Closed, Terrace],
    outer: &[Slabs, Slabs, Slabs, Villas],
    skyline: Skyline::Outside,
    peak: 5.0,
    glass: 0.45,
    tree: Tree::Leaf,
    park: 0.10,
    leaf: 0.6,
    green: 0x4b6b3d,
    land: 0x717849,
    paving: 0x918c81,
};
/// Broad rings and avenues, grand yellow blocks and long estates.
static RUSSIA: Look = Look {
    streets: Streets::Rings,
    block: (3.9, 3.2),
    street: 0.95,
    walls: &[0xd9c48f, 0xcdbf9f, 0xd8d2c4, 0xc3b391, 0xc9a98a, 0xbfc3c0],
    roofs: &[0x5f7a6c, 0x6b6f70, 0x7d5b4d, 0x77797a],
    roof: Roof::Tiled,
    height: (0.8, 1.7),
    inner: &[Closed, Closed, Slabs],
    outer: &[Slabs, Slabs, Slabs, Points],
    skyline: Skyline::Many,
    peak: 6.0,
    glass: 0.15,
    tree: Tree::Fir,
    park: 0.13,
    leaf: 0.7,
    green: 0x43613f,
    land: 0x6a7049,
    paving: 0x8a877f,
};
/// Low earth-coloured houses and a few estates below turquoise domes.
static CENTRAL_ASIA: Look = Look {
    streets: Streets::Grid,
    block: (3.4, 2.9),
    street: 0.8,
    walls: &[0xd8c199, 0xcdb084, 0xe2d3b4, 0xc7ac85, 0xd9cdb8],
    roofs: &[0xb9a27c, 0x8f8a80, 0xa58c6a, 0x7f8f92],
    roof: Roof::Sheet,
    height: (0.6, 1.1),
    inner: &[Slabs, Closed, Packed],
    outer: &[Packed, Villas, Slabs],
    skyline: Skyline::Core,
    peak: 3.5,
    glass: 0.3,
    tree: Tree::Leaf,
    park: 0.10,
    leaf: 0.55,
    green: 0x5a7444,
    land: 0xa08f62,
    paving: 0xa79b83,
};
/// A steep cluster of towers in a wide grid of houses and lawns.
static NORTH_AMERICA: Look = Look {
    streets: Streets::Grid,
    block: (3.5, 2.3),
    street: 0.72,
    walls: &[0xb06a50, 0xd6cbb8, 0x9d5f49, 0xe4ddcf, 0xbca88d, 0xa9b0b2],
    roofs: &[0x5d5a59, 0x6c625b, 0x51565d, 0x7a6a5e],
    roof: Roof::Tiled,
    height: (0.55, 1.5),
    inner: &[Points, Points, Closed],
    outer: &[Villas, Villas, Villas, Terrace],
    skyline: Skyline::Core,
    peak: 15.0,
    glass: 0.6,
    tree: Tree::Leaf,
    park: 0.07,
    leaf: 0.8,
    green: 0x4c713c,
    land: 0x6d7a4a,
    paving: 0x8e8d8a,
};
/// Bright houses on a colonial grid round the plaza, brick quarters at the edge.
static LATIN_AMERICA: Look = Look {
    streets: Streets::Grid,
    block: (2.7, 2.6),
    street: 0.5,
    walls: &[
        0xe9b872, 0xd98a63, 0xf0e6d2, 0x8fb4ad, 0xe3cf9f, 0xcf7a5d, 0xd9b0a0,
    ],
    roofs: &[0xbb6343, 0xad593b, 0xc87450, 0xa9998a],
    roof: Roof::Tiled,
    height: (0.6, 1.2),
    inner: &[Closed, Closed, Points],
    outer: &[Packed, Packed, Closed],
    skyline: Skyline::Many,
    peak: 9.0,
    glass: 0.3,
    tree: Tree::Palm,
    park: 0.07,
    leaf: 0.45,
    green: 0x4a7438,
    land: 0x7c7f4a,
    paving: 0xa39a88,
};
/// Low houses under metal roofs on red earth, with a small modern centre.
static AFRICA: Look = Look {
    streets: Streets::Lanes,
    block: (2.9, 2.6),
    street: 0.6,
    walls: &[0xd7b283, 0xc79664, 0xe4d2ad, 0xb9825a, 0xd9c6a4],
    roofs: &[0xa9adae, 0x8e9698, 0xb0633f, 0x9c5236, 0xc2bfb6, 0x7f8c93],
    roof: Roof::Sheet,
    height: (0.42, 0.8),
    inner: &[Packed, Points, Packed],
    outer: &[Packed, Villas, Packed],
    skyline: Skyline::Core,
    peak: 5.5,
    glass: 0.35,
    tree: Tree::Leaf,
    park: 0.06,
    leaf: 0.55,
    green: 0x5f7a3a,
    land: 0xa3764c,
    paving: 0xb08a62,
};
/// Flat sand-coloured houses round courtyards, minarets and palms.
static MIDDLE_EAST: Look = Look {
    streets: Streets::Lanes,
    block: (2.6, 2.4),
    street: 0.4,
    walls: &[0xe6d3aa, 0xdbc394, 0xefe3c8, 0xd3b888, 0xe9dcc0],
    roofs: &[0xd9c69c, 0xcdb78a, 0xe2d4b2, 0xc9b590],
    roof: Roof::Flat,
    height: (0.7, 1.3),
    inner: &[Closed, Packed, Closed],
    outer: &[Packed, Closed, Packed, Points],
    skyline: Skyline::Outside,
    peak: 7.0,
    glass: 0.5,
    tree: Tree::Palm,
    park: 0.04,
    leaf: 0.3,
    green: 0x667a42,
    land: 0xbca473,
    paving: 0xc6b288,
};
/// Crowded flat roofs in many colours, domes and dust.
static SOUTH_ASIA: Look = Look {
    streets: Streets::Lanes,
    block: (2.5, 2.2),
    street: 0.36,
    walls: &[
        0xe4c78f, 0xd99a7c, 0xefe5d2, 0x9fc0bd, 0xd8a9a0, 0xcfb48a, 0xe8d9b4,
    ],
    roofs: &[0xc9b795, 0xb5a284, 0xa98c74, 0xd2c6ac],
    roof: Roof::Flat,
    height: (0.6, 1.35),
    inner: &[Packed, Packed, Closed],
    outer: &[Packed],
    skyline: Skyline::Many,
    peak: 5.5,
    glass: 0.25,
    tree: Tree::Leaf,
    park: 0.06,
    leaf: 0.5,
    green: 0x557538,
    land: 0x968a55,
    paving: 0xb09d7b,
};
/// Shophouses under orange tiles, palms and scattered towers.
static SOUTHEAST_ASIA: Look = Look {
    streets: Streets::Lanes,
    block: (3.0, 2.2),
    street: 0.5,
    walls: &[0xefe6d3, 0xe6cf9e, 0xcfd8cc, 0xe0b48f, 0xf2ecdf],
    roofs: &[0xc3643c, 0xb35735, 0xcf7a4b, 0x8d5a46, 0x6f8793],
    roof: Roof::Tiled,
    height: (0.55, 1.05),
    inner: &[Terrace, Packed, Points],
    outer: &[Packed, Villas, Terrace],
    skyline: Skyline::Many,
    peak: 10.5,
    glass: 0.5,
    tree: Tree::Palm,
    park: 0.08,
    leaf: 0.75,
    green: 0x3f7337,
    land: 0x5f7a40,
    paving: 0x9f988a,
};
/// Wide avenues between ranks of flats, with towers all over.
static CHINA: Look = Look {
    streets: Streets::Grid,
    block: (3.9, 3.4),
    street: 0.9,
    walls: &[0xdad3c5, 0xcfc3b0, 0xe4dfd4, 0xc9b9a6, 0xc4c8c8, 0xd2b7a0],
    roofs: &[0x7b8084, 0x8b8a86, 0x6d7276, 0x9a6a54],
    roof: Roof::Flat,
    height: (0.8, 1.6),
    inner: &[Slabs, Points, Slabs],
    outer: &[Slabs, Slabs, Slabs, Packed],
    skyline: Skyline::Many,
    peak: 11.0,
    glass: 0.45,
    tree: Tree::Leaf,
    park: 0.08,
    leaf: 0.5,
    green: 0x4c6d3f,
    land: 0x74794c,
    paving: 0x96928a,
};
/// Small dark-roofed houses without end, and dense mid-rise along the main streets.
static JAPAN: Look = Look {
    streets: Streets::Grid,
    block: (2.5, 2.0),
    street: 0.36,
    walls: &[0xe5e1d8, 0xd4cec2, 0xeeebe4, 0xc2b7a6, 0xb4b9bb, 0xd8c8b2],
    roofs: &[0x4e5a68, 0x5b6470, 0x47525d, 0x6b6d70, 0x7b5c4d],
    roof: Roof::Tiled,
    height: (0.5, 1.3),
    inner: &[Points, Packed, Points],
    outer: &[Packed],
    skyline: Skyline::Many,
    peak: 9.5,
    glass: 0.5,
    tree: Tree::Leaf,
    park: 0.06,
    leaf: 0.35,
    green: 0x42663c,
    land: 0x5f7046,
    paving: 0x918f8b,
};
/// Bungalows and gardens round a compact cluster of towers.
static OCEANIA: Look = Look {
    streets: Streets::Grid,
    block: (3.3, 2.5),
    street: 0.62,
    walls: &[0xe9e1d0, 0xc98a68, 0xdccbae, 0xb9765a, 0xf0ebdf],
    roofs: &[0xb25c42, 0xa9acac, 0x8f5140, 0x6e7579, 0xc7c4ba],
    roof: Roof::Tiled,
    height: (0.5, 1.2),
    inner: &[Points, Closed],
    outer: &[Villas],
    skyline: Skyline::Core,
    peak: 11.0,
    glass: 0.75,
    tree: Tree::Leaf,
    park: 0.10,
    leaf: 0.8,
    green: 0x587540,
    land: 0x7f8250,
    paving: 0x989489,
};
