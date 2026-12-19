/// Active camera perspective mode toggled with F5 or C.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CameraPerspective {
    /// First-person eyes view with 3D held item.
    FirstPerson,
    /// Third-person spring-arm view behind the player.
    ThirdPersonBack,
    /// Third-person spring-arm view facing the player.
    ThirdPersonFront,
}
