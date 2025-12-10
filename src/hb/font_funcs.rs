//! Font callback functions for customizing glyph metrics.
//!
//! This module provides [`FontFuncs`] and [`FontFuncsBuilder`], analogous to
//! HarfBuzz's `hb_font_funcs_t`. They allow overriding how glyph metrics
//! (advances, origins, extents, etc.) are retrieved.

use read_fonts::types::{F2Dot14, GlyphId};

type NominalGlyphFn<'a> = &'a dyn Fn(u32) -> Option<GlyphId>;
type VariationGlyphFn<'a> = &'a dyn Fn(u32, u32) -> Option<GlyphId>;
type GlyphHAdvanceFn<'a> = &'a dyn Fn(GlyphId) -> i32;
type GlyphVAdvanceFn<'a> = &'a dyn Fn(GlyphId) -> i32;
type GlyphHOriginFn<'a> = &'a dyn Fn(GlyphId) -> i32;
type GlyphVOriginFn<'a> = &'a dyn Fn(GlyphId) -> i32;
type GlyphExtentsFn<'a> = &'a dyn Fn(GlyphId, &[F2Dot14]) -> Option<GlyphExtents>;

/// Font callback functions for customizing glyph metrics.
#[derive(Clone, Default)]
pub struct FontFuncs<'a> {
    pub(crate) nominal_glyph: Option<NominalGlyphFn<'a>>,
    pub(crate) variation_glyph: Option<VariationGlyphFn<'a>>,
    pub(crate) glyph_h_advance: Option<GlyphHAdvanceFn<'a>>,
    pub(crate) glyph_v_advance: Option<GlyphVAdvanceFn<'a>>,
    pub(crate) glyph_h_origin: Option<GlyphHOriginFn<'a>>,
    pub(crate) glyph_v_origin: Option<GlyphVOriginFn<'a>>,
    pub(crate) glyph_extents: Option<GlyphExtentsFn<'a>>,
}

impl<'a> FontFuncs<'a> {
    /// Returns true if any callback is set.
    #[inline(always)]
    pub fn has_any(&self) -> bool {
        self.nominal_glyph.is_some()
            || self.variation_glyph.is_some()
            || self.glyph_h_advance.is_some()
            || self.glyph_v_advance.is_some()
            || self.glyph_h_origin.is_some()
            || self.glyph_v_origin.is_some()
            || self.glyph_extents.is_some()
    }
}

/// Builder for [`FontFuncs`].
#[derive(Clone, Default)]
pub struct FontFuncsBuilder<'a> {
    funcs: FontFuncs<'a>,
}

impl<'a> FontFuncsBuilder<'a> {
    /// Creates a new empty builder.
    #[inline(always)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the callback for mapping Unicode codepoints to glyph IDs.
    #[inline(always)]
    pub fn nominal_glyph(mut self, f: NominalGlyphFn<'a>) -> Self {
        self.funcs.nominal_glyph = Some(f);
        self
    }

    /// Sets the callback for mapping codepoint + variation selector to glyph ID.
    #[inline(always)]
    pub fn variation_glyph(mut self, f: VariationGlyphFn<'a>) -> Self {
        self.funcs.variation_glyph = Some(f);
        self
    }

    /// Sets the callback for horizontal glyph advance (single glyph).
    #[inline(always)]
    pub fn glyph_h_advance(mut self, f: GlyphHAdvanceFn<'a>) -> Self {
        self.funcs.glyph_h_advance = Some(f);
        self
    }

    /// Sets the callback for vertical glyph advance.
    #[inline(always)]
    pub fn glyph_v_advance(mut self, f: GlyphVAdvanceFn<'a>) -> Self {
        self.funcs.glyph_v_advance = Some(f);
        self
    }

    /// Sets the callback for horizontal glyph origin.
    #[inline(always)]
    pub fn glyph_h_origin(mut self, f: GlyphHOriginFn<'a>) -> Self {
        self.funcs.glyph_h_origin = Some(f);
        self
    }

    /// Sets the callback for vertical glyph origin.
    #[inline(always)]
    pub fn glyph_v_origin(mut self, f: GlyphVOriginFn<'a>) -> Self {
        self.funcs.glyph_v_origin = Some(f);
        self
    }

    /// Sets the callback for glyph extents (bounding box).
    #[inline(always)]
    pub fn glyph_extents(mut self, f: GlyphExtentsFn<'a>) -> Self {
        self.funcs.glyph_extents = Some(f);
        self
    }

    /// Builds the [`FontFuncs`] with the configured callbacks.
    #[inline(always)]
    pub fn build(self) -> FontFuncs<'a> {
        self.funcs
    }
}

/// Glyph bounding box extents in font units.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlyphExtents {
    /// Left side of glyph from origin.
    pub x_bearing: i32,
    /// Top side of glyph from origin.
    pub y_bearing: i32,
    /// Distance from left to right side.
    pub width: i32,
    /// Distance from top to bottom side.
    pub height: i32,
}
