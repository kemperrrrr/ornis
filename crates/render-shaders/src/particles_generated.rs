//! Re-export of the translated GPU particle shader metadata from
//! [`ornis_render_particles::shader`] plus its `naga` validation gates.

pub use ornis_render_particles::shader::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_wgsl(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name} must parse: {e}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
    }

    #[test]
    fn particles_generated_validates_with_naga() {
        assert_valid_wgsl("particles_generated", wgsl_source());
    }

    #[test]
    fn the_msaa_variant_declares_a_multisampled_depth() {
        let source = wgsl_source_for_samples(ornis_render_core::MSAA_SAMPLE_COUNT);
        assert_valid_wgsl("particles_msaa_generated", source);
        assert!(source.contains("texture_depth_multisampled_2d"));
        assert!(!wgsl_source().contains("texture_depth_multisampled_2d"));
    }

    #[test]
    fn particles_generated_contains_every_entry() {
        let module = naga::front::wgsl::parse_str(wgsl_source()).expect("parse");
        for entry in [
            SIMULATE_ENTRY,
            SPAWN_ENTRY,
            SUBEVENTS_ENTRY,
            PAD_ENTRY,
            CLEAR_ENTRY,
            SORT_ENTRY,
            ARGS_ENTRY,
        ] {
            assert_eq!(
                super::super::entry_stage(&module, entry),
                Some(naga::ShaderStage::Compute),
                "{entry}"
            );
        }
        assert_eq!(
            super::super::entry_stage(&module, VS_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, VS_MESH_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, VS_TRAIL_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, FS_ENTRY),
            Some(naga::ShaderStage::Fragment)
        );
    }

    #[test]
    fn particle_resources_cover_shader_and_layout() {
        let module = naga::front::wgsl::parse_str(wgsl_source()).expect("parse");
        let bindings = super::super::declared_bindings(&module);
        for resource in COMPUTE_RESOURCES.iter().chain(DRAW_RESOURCES.iter()) {
            assert!(
                bindings.contains(&(resource.group, resource.binding)),
                "missing {}",
                resource.name
            );
        }
    }
}
