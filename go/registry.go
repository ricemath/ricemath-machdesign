package machdesign

// Implemented lists the C names (without the prefix rm_machdesign_) that this package has.
// The coverage test compares it with capi/include/ricemath_machdesign.h.
var Implemented = map[string]bool{
	"helical_spring_direct_shear_factor":           true,
	"helical_spring_direct_shear_factor_u":         true,
	"helical_spring_direct_shear_factor_propagate": true,
	"helical_spring_stress":                        true,
	"helical_spring_stress_u":                      true,
	"helical_spring_stress_propagate":              true,
	"helical_spring_stress_k":                      true,
	"helical_spring_stress_k_u":                    true,
	"helical_spring_stress_k_propagate":            true,
	"helical_spring_rate":                          true,
	"helical_spring_rate_u":                        true,
	"helical_spring_rate_propagate":                true,
	"helical_spring_active_coils":                  true,
	"helical_spring_solid_length":                  true,
	"helical_spring_surge_frequency":               true,
	"hertz_sphere_contact":                         true,
	"hertz_sphere_contact_u":                       true,
	"hertz_sphere_contact_propagate":               true,
	"hertz_cylinder_contact":                       true,
	"hertz_cylinder_contact_u":                     true,
	"hertz_cylinder_contact_propagate":             true,
}
