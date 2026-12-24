//! Bindet die Oberfläche ein: Die QML-Dateien werden ins Programm eingebettet (qrc), und aus
//! src/backend.rs erzeugt cxx-qt die Klasse, über die QML die Rust-Logik anspricht.

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        // Dieselbe Kennung wie mikos_cockpit_core::APP_ID; QML importiert sie unter diesem Namen.
        QmlModule::new("io.github.erebus04.mikoscockpit").qml_files([
            "qml/Main.qml",
            "qml/SelfTest.qml",
            "qml/Card.qml",
            "qml/SectionHeading.qml",
            "qml/MoreText.qml",
            "qml/PillButton.qml",
            "qml/StartPage.qml",
            "qml/SoftwarePage.qml",
            "qml/AppImagePage.qml",
            "qml/Hinweis.qml",
            "qml/OverviewPage.qml",
            "qml/WallpaperPage.qml",
            "qml/CropPreview.qml",
            "qml/LayoutPage.qml",
            "qml/LayoutSketch.qml",
            "qml/InfoPage.qml",
            "qml/ThemePage.qml",
            "qml/ThemeSketch.qml",
            "qml/ProfilePage.qml",
            "qml/SettingSketch.qml",
            "qml/SystemPage.qml",
            "qml/Chip.qml",
            "qml/PageSection.qml",
            "qml/SysItemRow.qml",
            "qml/SysItemBlock.qml",
            "qml/BodyText.qml",
            "qml/StatusRow.qml",
            "qml/AppIcon.qml",
            "qml/SearchPanel.qml",
            "qml/SystemUpdates.qml",
            "qml/SystemHealth.qml",
            "qml/SystemSleep.qml",
            "qml/SystemKernel.qml",
            "qml/SystemDevices.qml",
            "qml/DockSection.qml",
            "qml/ZoneSection.qml",
            "qml/SystemMove.qml",
            "qml/CameraView.qml",
            "qml/SystemDrivers.qml",
            "qml/SystemPower.qml",
            "qml/SystemSources.qml",
            "qml/SystemSnapshots.qml",
            "qml/SystemSnapshotNew.qml",
            "qml/SystemSnapshotRestore.qml",
            "qml/SystemCleanup.qml",
            "qml/PrinterPage.qml",
            "qml/VelaPage.qml",
            "qml/InstallPage.qml",
            "qml/FindsPage.qml",
            "qml/FlatpakDialog.qml",
        ]),
    )
    .files(["src/backend.rs", "src/wallpapers.rs", "src/layouts.rs", "src/themes.rs", "src/profiles.rs", "src/system.rs", "src/devices.rs", "src/moving.rs", "src/dock.rs", "src/software.rs", "src/appimages.rs", "src/hinweis.rs", "src/printers.rs", "src/vela.rs", "src/imaging.rs", "src/installer.rs", "src/instance.rs", "src/finds.rs"])
    // Bildverarbeitung mit Qt (lesen, zuschneiden, speichern)
    .include_dir("cpp")
    .cpp_files(["cpp/imaging.cpp", "cpp/imaging.h"])
    .build();
}
