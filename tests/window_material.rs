// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_platform::{
    HostPlatform, MaterialRequest, PlatformInfo, TransparencyFallback, WindowMaterial,
    apply_material, current_platform_info, resolve_material,
};

#[test]
fn public_contract_round_trip() {
    let request = MaterialRequest {
        requested: WindowMaterial::Mica,
        blur: true,
        respect_reduced_transparency: true,
        fallback: TransparencyFallback::Solid,
        prefer: Some(WindowMaterial::Acrylic),
    };
    let platform = PlatformInfo::windows();
    let resolved = resolve_material(request, platform);
    assert_eq!(resolved.requested, WindowMaterial::Mica);
    assert_eq!(resolved.applied, WindowMaterial::Acrylic);
    assert!(resolved.compositor_blur);
    assert_eq!(resolved.hint, None);
    let other = PlatformInfo::unavailable(HostPlatform::Other);
    assert_eq!(
        apply_material(0, request, other).applied,
        WindowMaterial::Solid
    );
    #[cfg(all(unix, not(target_os = "macos")))]
    assert_eq!(current_platform_info().host, HostPlatform::Linux);
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn linux_detection_is_re_exported() {
    use std::collections::HashMap;

    let env = HashMap::from([(
        "HYPRLAND_INSTANCE_SIGNATURE".to_owned(),
        "wayland-1".to_owned(),
    )]);
    let info = corvnox_platform::detect_linux_material_from_env(&env);
    assert_eq!(info.host, HostPlatform::Linux);
    assert_eq!(info.compositor.as_str(), "hyprland");
    assert!(info.supports_blur);
    assert!(info.compositor_blur);
}
