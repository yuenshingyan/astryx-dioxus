//! Resolve the edge spring at release, while the glide itself is tempo independent.

use std::fmt::{self, Display, Formatter};

use wasm_bindgen::JsValue;

use super::super::resolve_motion::{ResolveError, resolve_spring};
use super::super::role_value::browser::get;
use super::super::roles::RegistryError;
use super::super::uikit::scroll::{register_scroll_table, scroll};
use super::{Coast, CoastError, CoastOptions, Translation, coast};

#[derive(Debug)]
pub(crate) enum CoastRoleError {
    Registry(RegistryError),
    Boundary(JsValue),
    Spring(ResolveError),
    Curve(CoastError),
}

impl Display for CoastRoleError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registry(error) => Display::fmt(error, f),
            Self::Boundary(error) => {
                write!(f, "motion coast could not read the edge spring: {error:?}")
            }
            Self::Spring(error) => Display::fmt(error, f),
            Self::Curve(error) => Display::fmt(error, f),
        }
    }
}

impl std::error::Error for CoastRoleError {}

pub(crate) fn coast_with_roles(
    presentation: impl FnMut(Translation, Option<f64>) -> f64,
    velocity: [Option<f64>; 2],
    mut options: CoastOptions,
    bounce_role: Option<&JsValue>,
    tempo: impl FnOnce() -> f64,
    threshold: impl Fn(Translation) -> f64,
) -> Result<[Option<Coast>; 2], CoastRoleError> {
    register_scroll_table().map_err(CoastRoleError::Registry)?;
    if let Some(bounce) = bounce_role {
        options.bounce = Some(resolve_spring(bounce, tempo).map_err(CoastRoleError::Spring)?);
    } else if options.bounce.is_none() {
        let table = scroll().map_err(CoastRoleError::Registry)?;
        let bounce = get(table.as_ref(), "bounce").map_err(CoastRoleError::Boundary)?;
        options.bounce = Some(resolve_spring(&bounce, tempo).map_err(CoastRoleError::Spring)?);
    }
    coast(presentation, velocity, options, threshold).map_err(CoastRoleError::Curve)
}
