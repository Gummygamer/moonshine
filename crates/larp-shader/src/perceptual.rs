use std::sync::OnceLock;

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_MOONSHINE_PERCEPTUAL").as_deref() == Ok("1"))
}

pub(crate) fn material(container: &[u8]) -> Option<(&'static str, f32)> {
    let end = container.windows(8).position(|w| w == b"_Wrapped")?;
    let head = &container[..end];
    let start = head
        .iter()
        .rposition(|b| !b.is_ascii_alphanumeric() && *b != b'_')
        .map_or(0, |i| i + 1);
    let name = std::str::from_utf8(&head[start..])
        .ok()?
        .strip_prefix("PS_")?;
    let (pass, hash) = name.rsplit_once('_')?;
    if hash.len() != 8 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    if pass == "PBR_MATERIAL_SKIN"
        || pass.starts_with("PBR_MATERIAL_SKIN_")
    {
        Some(("skin/ped", -0.75))
    } else if pass.starts_with("DeferredPedTextured") {
        Some(("skin/ped", -0.5))
    } else if pass == "PBR_MATERIAL_HAIR"
        || pass.starts_with("PBR_MATERIAL_HAIR_")
        || pass == "HairStrandGBuffer"
    {
        Some(("hair", -0.375))
    } else if pass.starts_with("PropVehicleDeferred")
        || (pass.starts_with("VehicleLivery") && pass.contains("Deferred"))
    {
        Some(("vehicle", -0.625))
    } else if pass == "ResolveWaterSurface" {
        Some(("water", -0.375))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_colour_passes() {
        for (name, expected) in [
            ("PBR_MATERIAL_SKIN", "skin/ped"),
            ("HairStrandGBuffer", "hair"),
            ("VehicleLiveryOnDetailMapsOffDeferred", "vehicle"),
            ("ResolveWaterSurface", "water"),
        ] {
            let s = format!("g:PS_{name}_a0e5e558_Wrapped");
            assert_eq!(material(s.as_bytes()).unwrap().0, expected);
        }
        for s in [
            "PS_MinimapWaterDraw_01234567_Wrapped",
            "PS_AlphaPrepass_BackFace_01234567_Wrapped",
            "VS_PBR_MATERIAL_SKIN_01234567_Wrapped",
            "PS_ResolveWaterSurface_x_Wrapped",
            "",
        ] {
            assert!(material(s.as_bytes()).is_none());
        }
    }
    #[test]
    fn selected_material_bias() {
        for (pass, bias) in [
            ("PBR_MATERIAL_SKIN", -0.75),
            ("DeferredPedTextured", -0.5),
            ("HairStrandGBuffer", -0.375),
            ("PropVehicleDeferred", -0.625),
            ("ResolveWaterSurface", -0.375),
        ] {
            let name = format!("PS_{pass}_12345678_Wrapped");
            assert_eq!(material(name.as_bytes()).unwrap().1, bias);
        }
    }
}
