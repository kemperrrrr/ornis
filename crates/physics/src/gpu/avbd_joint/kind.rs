/// Joint kinds whose complete primal/dual state is handled on the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuJointKind {
    /// Three linear anchor constraints; no angular equality rows.
    Ball,
    /// Three linear and three angular equality constraints.
    Fixed,
    /// Hinge: three linear anchor rows, two angular rows perpendicular to the
    /// hinge axis, and an optional one-sided angular limit.
    Revolute,
    /// Slider: two linear rows perpendicular to the slide axis, two angular
    /// rows, and an optional one-sided linear limit.
    Prismatic,
    /// Distance rod: one linear equality row along the anchor delta.
    Distance,
    /// Rope: one one-sided linear row that pulls only past the maximum.
    Rope,
    /// Spring: one fixed-penalty linear row about the rest length, no dual.
    Spring,
    /// Wheel: two perpendicular linear rows, two axle angular rows and a
    /// suspension spring (or a rigid slide row at zero frequency).
    Wheel,
    /// SixDof: per-axis free/locked/limited linear and angular rows in body
    /// A's assembly frame.
    SixDof,
    /// Free 6-DOF motor: no position rows; its deadbeat velocity impulse runs
    /// on the host before the sweep.
    Motor,
    /// Gear: one shared row coupling the coordinates of two coordinated
    /// revolute/prismatic joint records, with step-start phase memory.
    Gear,
}

/// Rows of the three-lane constraint domains (anchor linear, weld angular).
const FULL_ROWS: f32 = 3.0;
/// Rows in the plane perpendicular to a hinge/slide axis.
const TANGENT_ROWS: f32 = 2.0;

impl GpuJointKind {
    /// Device kind code (`SCENE_JOINT_KIND`).
    // qual:allow(dry, boilerplate) reason: "one arm per kind is the ABI mapping itself; a table would not be shorter"
    pub(super) fn code(self) -> f32 {
        let code = match self {
            Self::Ball => ornis_gpu_avbd::JOINT_KIND_BALL,
            Self::Fixed => ornis_gpu_avbd::JOINT_KIND_FIXED,
            Self::Revolute => ornis_gpu_avbd::JOINT_KIND_REVOLUTE,
            Self::Prismatic => ornis_gpu_avbd::JOINT_KIND_PRISMATIC,
            Self::Distance => ornis_gpu_avbd::JOINT_KIND_DISTANCE,
            Self::Rope => ornis_gpu_avbd::JOINT_KIND_ROPE,
            Self::Spring => ornis_gpu_avbd::JOINT_KIND_SPRING,
            Self::Wheel => ornis_gpu_avbd::JOINT_KIND_WHEEL,
            Self::SixDof => ornis_gpu_avbd::JOINT_KIND_SIXDOF,
            Self::Motor => ornis_gpu_avbd::JOINT_KIND_MOTOR,
            Self::Gear => ornis_gpu_avbd::JOINT_KIND_GEAR,
        };
        code as f32
    }

    /// Linear equality rows this kind stamps (`SCENE_JOINT_LIN_ROWS`).
    pub(super) fn linear_rows(self) -> f32 {
        match self {
            Self::Ball | Self::Fixed | Self::Revolute => FULL_ROWS,
            // Two perpendicular rows plus the suspension/rigid-slide row.
            Self::Wheel => FULL_ROWS,
            Self::Prismatic => TANGENT_ROWS,
            Self::Distance | Self::Rope | Self::Spring => 1.0,
            Self::SixDof => FULL_ROWS,
            Self::Motor => 0.0,
            // One shared row that may stamp in the linear domain, the angular
            // domain or both, depending on the coordinated joints' kinds.
            Self::Gear => 1.0,
        }
    }

    /// Angular equality rows this kind stamps (`SCENE_JOINT_ANG_ROWS`).
    pub(super) fn angular_rows(self) -> f32 {
        match self {
            Self::Ball | Self::Distance | Self::Rope | Self::Spring | Self::Motor => 0.0,
            Self::Fixed | Self::SixDof => FULL_ROWS,
            Self::Revolute | Self::Prismatic | Self::Wheel => TANGENT_ROWS,
            // See the linear count: the gear row's domain follows its sides.
            Self::Gear => 1.0,
        }
    }
}
