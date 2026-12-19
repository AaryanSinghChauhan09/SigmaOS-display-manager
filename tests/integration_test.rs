// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_display_manager::{DisplaySession, SessionStatus, SessionType};

#[test]
fn display_session_lifecycle_transitions() {
    // Arrange
    let mut sess = DisplaySession::new(
        "sigma".to_string(),
        SessionType::Wayland,
        "startxfce4".to_string(),
    );

    // Act & Assert
    assert!(!sess.is_active());
    sess.set_desktop_environment("XFCE".to_string());
    sess.set_status(SessionStatus::Active);
    assert!(sess.is_active());
}
