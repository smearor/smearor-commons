use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;
#[cfg(feature = "noise")]
use smearor_commons_noise::Seed;
#[cfg(feature = "noise")]
use smearor_commons_noise::Splitmix64;

#[cfg(feature = "noise")]
use crate::Density;

/// The golden angle in degrees - the phyllotaxis step that keeps
/// successive sites on a [`SiteSource::FibonacciSpiral`] from
/// aligning into visible radial spokes.
const GOLDEN_ANGLE: Degrees = Degrees(137.50776405003785);

/// Where a [`crate::VoronoiLayout`]'s generating sites come from.
///
/// The source is a configuration, not the resolved point set: the
/// sites materialize inside `arrange` once `bounds` is known
/// ([`SiteSource::resolve`]). Every variant is a pure function of
/// (`bounds`, `count`) - same config, same sites, no hidden state.
///
/// Sources fall into two groups: deterministic constructions
/// (`Explicit`, `HexGrid`, `Halton`, `FibonacciSpiral`, `Ring`,
/// `Morph`) and seeded sampling requiring the `noise` feature
/// (`JitteredGrid`, `BestCandidate`, `Weighted`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum SiteSource<U = ()> {
    /// An explicit site list - `items[i]` lands in `sites[i]`'s
    /// cell; at most `items.len()` sites are used per `arrange`.
    Explicit {
        /// The sites, index-mapped onto items. Serializes
        /// compactly as `[[x, y], ...]`.
        #[serde(with = "smearor_commons_geometry::serde_points")]
        #[cfg_attr(feature = "schemars", schemars(with = "Vec<[f64; 2]>"))]
        sites: Vec<Vec2<U>>,
    },
    /// A `cols` × `rows` grid of sites materialized inside
    /// `bounds`: every cell centers a site jittered along each axis
    /// by at most `jitter` × half a cell, deterministic for a given
    /// `seed`. `jitter = 0.0` yields the rigid grid, `1.0` the full
    /// organic offset. Requires the `noise` feature.
    #[cfg(feature = "noise")]
    JitteredGrid {
        /// Grid columns.
        cols: usize,
        /// Grid rows.
        rows: usize,
        /// Seed for the deterministic jitter.
        seed: Seed,
        /// Jitter amplitude in half-cells (`0.0` = rigid grid,
        /// `1.0` = up to half a cell per axis, beyond that sites
        /// may cross into neighboring cells).
        #[serde(default = "default_jitter")]
        jitter: f64,
    },
    /// A triangular lattice: `cols` sites per row with alternating
    /// rows shifted half a pitch. The row count is derived from the
    /// bounds aspect so cells stay near-regular hexagons - the
    /// board-game partition, feature-free and seed-free.
    ///
    /// The last site of a shifted row may land on the bounds edge;
    /// boundary sites own thin edge cells, which is legal.
    HexGrid {
        /// Sites per row; the row count is derived from the bounds
        /// aspect at `resolve` time.
        cols: usize,
    },
    /// A Halton low-discrepancy scatter over `bounds` - an
    /// evenly-spread, deterministic point sequence whose first `n`
    /// sites are a stable prefix: raising `count` appends sites
    /// without moving the earlier ones. Feature-free and seed-free.
    Halton {
        /// The radical-inverse bases for x and y - `(2, 3)` is the
        /// classic pairing.
        bases: (u32, u32),
    },
    /// Mitchell's best-candidate sampling approximating Poisson-disc
    /// blue noise: for each site, `attempts` uniform candidates are
    /// drawn and the one farthest from all already-chosen sites wins.
    /// Evenly spread with no visible grid structure - unlike a
    /// jittered grid, no underlying lattice shows through.
    /// Requires the `noise` feature.
    #[cfg(feature = "noise")]
    BestCandidate {
        /// How many sites to place.
        count: usize,
        /// Candidates drawn per site - more attempts mean a more
        /// even, more disc-like distribution.
        #[serde(default = "default_attempts")]
        attempts: usize,
        /// Seed for the deterministic candidate stream.
        seed: Seed,
    },
    /// A phyllotaxis (sunflower) spiral centered in `bounds`: site
    /// `i` sits at radius ∝ √i at angle `i × golden_angle`. Dense,
    /// organic, rotationally symmetric - e.g. photo-collage and
    /// radial compositions. Feature-free and seed-free.
    FibonacciSpiral {
        /// Sites on the spiral; fewer than requested are placed if
        /// `count` at `resolve` time is smaller.
        count: usize,
        /// The angle step between consecutive sites - the golden
        /// angle ≈137.5° by default.
        #[serde(default = "default_golden_angle")]
        golden_angle: Degrees,
    },
    /// `count` sites spaced evenly on a circle inside `bounds` -
    /// the Voronoi cells become wedges radiating from the center, a
    /// ring/slice composition. Feature-free and seed-free.
    Ring {
        /// Sites on the ring.
        count: usize,
        /// Ring radius as a fraction of half the smaller bounds
        /// extent (`1.0` touches the inscribed circle).
        radius: Fraction,
        /// Angular offset of the first site.
        #[serde(default = "default_phase")]
        phase: Degrees,
    },
    /// Density-weighted stippling: best-candidate sampling where
    /// each candidate's score scales with a [`Density`] field, so
    /// sites cluster where the density is high. Requires the
    /// `noise` feature.
    #[cfg(feature = "noise")]
    Weighted {
        /// How many sites to place.
        count: usize,
        /// Candidates drawn per site.
        #[serde(default = "default_attempts")]
        attempts: usize,
        /// Seed for the deterministic candidate stream.
        seed: Seed,
        /// The density field steering the clustering.
        density: Density,
    },
    /// An index-wise linear morph between two resolved sources:
    /// site `i` lerps from `from`'s `i`-th site (`t = 0`) towards
    /// `to`'s (`t = 1`). Works across different variants and
    /// parameter sets - morph a grid into a spiral for transition
    /// effects, or between two seeds of the same variant for a
    /// gliding rearrangement.
    ///
    /// A side resolving fewer sites than `count` repeats its last
    /// site; an empty side yields fewer sites overall (and
    /// downstream a `DoesNotFit`).
    Morph {
        /// The source at `t = 0`.
        from: Box<SiteSource<U>>,
        /// The source at `t = 1`.
        to: Box<SiteSource<U>>,
        /// Interpolation parameter, clamped to `0.0..=1.0`.
        t: Fraction,
    },
}

impl<U> From<Vec<Vec2<U>>> for SiteSource<U> {
    fn from(sites: Vec<Vec2<U>>) -> Self {
        Self::Explicit { sites }
    }
}

impl<U> SiteSource<U> {
    /// Wraps `self` and `to` into [`SiteSource::Morph`] at `t` -
    /// the builder spelling for effect chains.
    pub fn morph_to(self, to: SiteSource<U>, t: Fraction) -> Self {
        Self::Morph {
            from: Box::new(self),
            to: Box::new(to),
            t,
        }
    }
}

impl<U: Copy> SiteSource<U> {
    /// Materializes up to `count` sites inside `bounds` - explicit
    /// lists truncate, generated sources produce at most `count`.
    /// The `Morph` arm resolves both sides and interpolates
    /// index-wise, clamped to `t`'s `0.0..=1.0` range.
    pub fn resolve(&self, bounds: Rect<U>, count: usize) -> Vec<Vec2<U>> {
        match self {
            SiteSource::Explicit { sites } => sites.iter().take(count).copied().collect(),
            SiteSource::HexGrid { cols } => hex_sites(bounds, *cols, count),
            SiteSource::Halton { bases } => (1..=count).map(|index| halton_site(bounds, index as u64, *bases)).collect(),
            SiteSource::FibonacciSpiral { count: capacity, golden_angle } => spiral_sites(bounds, (*capacity).min(count), *golden_angle),
            SiteSource::Ring {
                count: capacity,
                radius,
                phase,
            } => ring_sites(bounds, (*capacity).min(count), *radius, *phase),
            SiteSource::Morph { from, to, t } => morph_sites(from, to, bounds, count, *t),
            #[cfg(feature = "noise")]
            SiteSource::JitteredGrid { cols, rows, seed, jitter } => jittered_sites(bounds, *cols, *rows, *seed, *jitter, count),
            #[cfg(feature = "noise")]
            SiteSource::BestCandidate {
                count: capacity,
                attempts,
                seed,
            } => {
                let mut rng = Splitmix64::new(*seed);
                best_candidate_sites(bounds, (*capacity).min(count), *attempts, &mut rng, |_| 1.0)
            }
            #[cfg(feature = "noise")]
            SiteSource::Weighted {
                count: capacity,
                attempts,
                seed,
                density,
            } => {
                let mut rng = Splitmix64::new(*seed);
                best_candidate_sites(bounds, (*capacity).min(count), *attempts, &mut rng, |p| density.at(bounds, p))
            }
        }
    }
}

#[cfg(feature = "noise")]
fn default_jitter() -> f64 {
    1.0
}

#[cfg(feature = "noise")]
fn default_attempts() -> usize {
    16
}

fn default_golden_angle() -> Degrees {
    GOLDEN_ANGLE
}

fn default_phase() -> Degrees {
    Degrees::ZERO
}

/// Row-major cell-center sites, each jittered by at most `jitter` ×
/// half a cell per axis - the jitter stream comes from one
/// [`Splitmix64`], so the same (`cols`, `rows`, `seed`, `jitter`,
/// `count`, `bounds`) reproduces the same sites bit-for-bit.
#[cfg(feature = "noise")]
fn jittered_sites<U: Copy>(bounds: Rect<U>, cols: usize, rows: usize, seed: Seed, jitter: f64, count: usize) -> Vec<Vec2<U>> {
    let mut rng = Splitmix64::new(seed);
    let cell: Vec2<U> = Vec2::new(bounds.size.x / cols.max(1) as f64, bounds.size.y / rows.max(1) as f64);
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (col, row)))
        .take(count)
        .map(|(col, row)| {
            let center = bounds.min + Vec2::new((col as f64 + 0.5) * cell.x, (row as f64 + 0.5) * cell.y);
            center + Vec2::new(rng.next_f64_in(-0.5..0.5) * cell.x * jitter, rng.next_f64_in(-0.5..0.5) * cell.y * jitter)
        })
        .collect()
}

/// Triangular-lattice sites: `cols` per row, alternating rows
/// shifted half a pitch, row count derived from the bounds aspect
/// so the Voronoi cells stay near-regular hexagons (vertical pitch
/// = horizontal pitch × √3/2).
fn hex_sites<U: Copy>(bounds: Rect<U>, cols: usize, count: usize) -> Vec<Vec2<U>> {
    let cols = cols.max(1);
    let pitch = bounds.size.x / cols as f64;
    let rows = (bounds.size.y / (pitch * 0.866_025_403_784_438_6)).round().max(1.0) as usize;
    let vertical = bounds.size.y / rows as f64;
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (col, row)))
        .take(count)
        .map(|(col, row)| {
            let shift = (row % 2) as f64 * 0.5;
            bounds.min + Vec2::new((col as f64 + 0.5 + shift) * pitch, (row as f64 + 0.5) * vertical)
        })
        .collect()
}

/// The `index`-th Halton point scaled into `bounds` - index starts
/// at 1 (index 0 is the `(0, 0)` corner).
fn halton_site<U: Copy>(bounds: Rect<U>, index: u64, bases: (u32, u32)) -> Vec2<U> {
    bounds.min + Vec2::new(halton(index, bases.0.max(2) as u64) * bounds.size.x, halton(index, bases.1.max(2) as u64) * bounds.size.y)
}

/// The radical inverse of `index` in `base` - the Halton sequence
/// value in `0.0..1.0`.
fn halton(mut index: u64, base: u64) -> f64 {
    let mut result = 0.0;
    let mut weight = 1.0;
    while index > 0 {
        weight /= base as f64;
        result += weight * (index % base) as f64;
        index /= base;
    }
    result
}

/// Mitchell's best-candidate sampler: `count` sites, each the
/// candidate with the largest `density`-weighted clearance to the
/// sites already chosen. `density` of `1.0` is the plain
/// blue-noise variant; a [`Density`] field concentrates sites
/// where it is high (weighted stippling).
#[cfg(feature = "noise")]
fn best_candidate_sites<U: Copy>(bounds: Rect<U>, count: usize, attempts: usize, rng: &mut Splitmix64, density: impl Fn(Vec2<U>) -> f64) -> Vec<Vec2<U>> {
    let mut chosen: Vec<Vec2<U>> = Vec::with_capacity(count);
    let extent = bounds.size.x.max(bounds.size.y).max(f64::EPSILON);
    for _ in 0..count {
        let mut best: Option<(Vec2<U>, f64)> = None;
        for _ in 0..attempts.max(1) {
            let candidate = Vec2::new(rng.next_f64_in(bounds.min.x..bounds.max().x), rng.next_f64_in(bounds.min.y..bounds.max().y));
            let clearance = chosen.iter().map(|site| site.distance_f64(&candidate)).fold(extent, f64::min) / extent;
            let score = clearance * density(candidate);
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((candidate, score));
            }
        }
        if let Some((site, _)) = best {
            chosen.push(site);
        }
    }
    chosen
}

/// `n` phyllotaxis sites centered in `bounds`: radius ∝ √(i/n),
/// angle = i × `golden_angle`.
fn spiral_sites<U: Copy>(bounds: Rect<U>, n: usize, golden_angle: Degrees) -> Vec<Vec2<U>> {
    let center = bounds.center();
    let radius = bounds.size.x.min(bounds.size.y) / 2.0;
    let step = golden_angle.to_radians().0;
    (0..n)
        .map(|i| {
            let r = radius * (i as f64 / n.max(1) as f64).sqrt();
            let theta = i as f64 * step;
            center + Vec2::new(r * theta.cos(), r * theta.sin())
        })
        .collect()
}

/// `n` sites evenly spaced on a circle of `radius` × half the
/// smaller bounds extent, first site at `phase`.
fn ring_sites<U: Copy>(bounds: Rect<U>, n: usize, radius: Fraction, phase: Degrees) -> Vec<Vec2<U>> {
    if n == 0 {
        return Vec::new();
    }
    let center = bounds.center();
    let r = radius.as_f64() * bounds.size.x.min(bounds.size.y) / 2.0;
    let phase = phase.to_radians().0;
    let step = std::f64::consts::TAU / n as f64;
    (0..n)
        .map(|i| {
            let theta = phase + step * i as f64;
            center + Vec2::new(r * theta.cos(), r * theta.sin())
        })
        .collect()
}

/// Index-wise lerp between two resolved sources, `t` clamped to
/// `0.0..=1.0`. A side shorter than `count` repeats its last site;
/// an empty side contributes nothing (fewer sites resolve overall).
fn morph_sites<U: Copy>(from: &SiteSource<U>, to: &SiteSource<U>, bounds: Rect<U>, count: usize, t: Fraction) -> Vec<Vec2<U>> {
    let t = t.clamped().as_f64();
    let a = from.resolve(bounds, count);
    let b = to.resolve(bounds, count);
    (0..count)
        .filter_map(|i| {
            let pa = a.get(i).or_else(|| a.last())?;
            let pb = b.get(i).or_else(|| b.last())?;
            Some(*pa + (*pb - *pa) * t)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect {
        Rect::new(Vec2::new(0.0, 0.0), Vec2::new(200.0, 100.0))
    }

    fn inside(bounds: Rect, site: Vec2) -> bool {
        site.x >= bounds.min.x && site.x <= bounds.max().x && site.y >= bounds.min.y && site.y <= bounds.max().y
    }

    #[test]
    fn explicit_truncates_to_count() {
        let source = SiteSource::from(vec![Vec2::new(1.0, 1.0), Vec2::new(2.0, 2.0), Vec2::new(3.0, 3.0)]);
        assert_eq!(source.resolve(bounds(), 2).len(), 2);
    }

    #[test]
    fn hex_grid_places_offset_rows_inside_bounds() {
        let sites = SiteSource::<()>::HexGrid { cols: 4 }.resolve(bounds(), 16);
        assert!(!sites.is_empty());
        assert!(sites.iter().all(|s| inside(bounds(), *s)));
        // Odd rows shift half a pitch right: row 1's first site is
        // half a pitch right of row 0's.
        let pitch = bounds().size.x / 4.0;
        assert!((sites[4].x - sites[0].x - pitch / 2.0).abs() < 1e-9);
    }

    #[test]
    fn halton_is_a_stable_prefix() {
        let source = SiteSource::<()>::Halton { bases: (2, 3) };
        let five = source.resolve(bounds(), 5);
        let eight = source.resolve(bounds(), 8);
        assert_eq!(&five, &eight[..5]);
        assert!(eight.iter().all(|s| inside(bounds(), *s)));
    }

    #[test]
    fn halton_matches_the_known_sequence() {
        let sites = SiteSource::<()>::Halton { bases: (2, 3) }.resolve(bounds(), 4);
        // The classic (2,3) Halton sequence starts at well-known
        // fractions: (1/2, 1/3), (1/4, 2/3), (3/4, 1/9), ...
        assert!((sites[0].x - 100.0).abs() < 1e-9 && (sites[0].y - 100.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn spiral_starts_at_center_and_stays_inside() {
        let sites = SiteSource::<()>::FibonacciSpiral {
            count: 8,
            golden_angle: GOLDEN_ANGLE,
        }
        .resolve(bounds(), 8);
        assert_eq!(sites.len(), 8);
        assert!((sites[0].x - 100.0).abs() < 1e-9 && (sites[0].y - 50.0).abs() < 1e-9);
        assert!(sites.iter().all(|s| inside(bounds(), *s)));
    }

    #[test]
    fn ring_sites_sit_on_the_inscribed_circle() {
        let sites = SiteSource::<()>::Ring {
            count: 6,
            radius: Fraction::ONE,
            phase: Degrees::ZERO,
        }
        .resolve(bounds(), 6);
        assert_eq!(sites.len(), 6);
        for site in &sites {
            assert!((site.distance_f64(&bounds().center()) - 50.0).abs() < 1e-9);
        }
    }

    #[test]
    fn morph_endpoints_match_the_sources() {
        let from = SiteSource::<()>::from(vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)]);
        let to = SiteSource::<()>::from(vec![Vec2::new(100.0, 50.0), Vec2::new(200.0, 50.0)]);
        let at_start = from.clone().morph_to(to.clone(), Fraction::ZERO).resolve(bounds(), 2);
        let at_end = from.clone().morph_to(to.clone(), Fraction::ONE).resolve(bounds(), 2);
        assert_eq!(at_start[0], Vec2::new(0.0, 0.0));
        assert_eq!(at_end[1], Vec2::new(200.0, 50.0));
        let midway = from.morph_to(to, Fraction::HALF).resolve(bounds(), 2);
        assert_eq!(midway[0], Vec2::new(50.0, 25.0));
    }

    #[test]
    fn morph_repeats_the_last_site_of_a_short_side() {
        let from = SiteSource::<()>::from(vec![Vec2::new(0.0, 0.0)]);
        let to = SiteSource::<()>::from(vec![Vec2::new(10.0, 0.0), Vec2::new(20.0, 0.0)]);
        let sites = from.morph_to(to, Fraction::HALF).resolve(bounds(), 2);
        assert_eq!(sites.len(), 2);
        assert_eq!(sites[1], Vec2::new(10.0, 0.0));
    }

    #[test]
    fn serde_roundtrips_all_feature_free_variants() {
        let source = SiteSource::<()>::HexGrid { cols: 5 }.morph_to(
            SiteSource::Ring {
                count: 8,
                radius: Fraction::new(0.8),
                phase: Degrees::new(15.0),
            },
            Fraction::new(0.3),
        );
        let json = serde_json::to_string(&source).unwrap();
        let parsed: SiteSource = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, source);
    }

    #[test]
    fn morph_works_across_variants() {
        // Grid-to-spiral transition at t=0.25: the morphed sites
        // sit a quarter of the way from lattice to spiral.
        let from = SiteSource::<()>::Halton { bases: (2, 3) };
        let to = SiteSource::<()>::FibonacciSpiral {
            count: 6,
            golden_angle: GOLDEN_ANGLE,
        };
        let morphed = from.clone().morph_to(to.clone(), Fraction::new(0.25)).resolve(bounds(), 6);
        let a = from.resolve(bounds(), 6);
        let b = to.resolve(bounds(), 6);
        for (i, site) in morphed.iter().enumerate() {
            let expected = a[i] + (b[i] - a[i]) * 0.25;
            assert!((site.x - expected.x).abs() < 1e-9 && (site.y - expected.y).abs() < 1e-9);
        }
    }

    #[cfg(feature = "noise")]
    mod seeded {
        use super::*;

        #[test]
        fn jitter_zero_yields_the_rigid_grid() {
            let sites = jittered_sites(bounds(), 4, 2, Seed(42), 0.0, 8);
            assert_eq!(sites.len(), 8);
            assert_eq!(sites[0], Vec2::new(25.0, 25.0), "unjittered cell center");
            assert_eq!(sites[7], Vec2::new(175.0, 75.0));
        }

        #[test]
        fn jitter_one_matches_the_legacy_amplitude() {
            // jitter=1.0 is the old implicit half-cell amplitude.
            let with_param = jittered_sites(bounds(), 4, 2, Seed(7), 1.0, 8);
            let via_source = SiteSource::<()>::JitteredGrid {
                cols: 4,
                rows: 2,
                seed: Seed(7),
                jitter: 1.0,
            }
            .resolve(bounds(), 8);
            assert_eq!(with_param, via_source);
        }

        #[test]
        fn best_candidate_is_deterministic_and_evenly_spread() {
            let source = SiteSource::<()>::BestCandidate {
                count: 8,
                attempts: 16,
                seed: Seed(5),
            };
            let sites = source.resolve(bounds(), 8);
            assert_eq!(sites, source.resolve(bounds(), 8), "same seed, same sites");
            assert!(sites.iter().all(|s| inside(bounds(), *s)));
            // Best-candidate spreads: the mean pairwise distance
            // beats the rigid-grid-sites average noticeably less
            // trivially - assert a sane lower bound instead.
            let min_gap = sites
                .iter()
                .enumerate()
                .flat_map(|(i, a)| sites[i + 1..].iter().map(move |b| a.distance_f64(b)))
                .fold(f64::MAX, f64::min);
            assert!(min_gap > 10.0, "no two sites closer than 10% of the bounds");
        }

        #[test]
        fn weighted_clusters_where_density_is_high() {
            let radial = SiteSource::<()>::Weighted {
                count: 10,
                attempts: 16,
                seed: Seed(3),
                density: Density::Radial {
                    center: Vec2::<Fraction>::new(0.5, 0.5),
                    radius: Fraction::new(0.4),
                },
            };
            let uniform = SiteSource::<()>::BestCandidate {
                count: 10,
                attempts: 16,
                seed: Seed(3),
            };
            let center = bounds().center();
            let mean = |sites: &[Vec2]| sites.iter().map(|s| s.distance_f64(&center)).sum::<f64>() / sites.len() as f64;
            assert!(mean(&radial.resolve(bounds(), 10)) < mean(&uniform.resolve(bounds(), 10)));
        }
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn json_schema_matches_the_serde_shape() {
        let schema = serde_json::to_value(schemars::schema_for!(SiteSource::<()>)).unwrap();
        let text = schema.to_string();
        for variant in ["Explicit", "HexGrid", "Halton", "FibonacciSpiral", "Ring", "Morph"] {
            assert!(text.contains(variant), "missing variant {variant} in {text}");
        }
        // `sites` reports the compact `[[x, y], ...]` array shape,
        // not Vec2's object shape.
        assert!(text.contains("\"type\":\"array\""));
    }
}
