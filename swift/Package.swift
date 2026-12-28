// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSht",
    products: [
        .library(name: "RiceMathSht", targets: ["RiceMathSht"]),
        .executable(name: "RiceMathShtExample", targets: ["RiceMathShtExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSht", path: "Sources/CRiceMathSht"),
        .target(name: "RiceMathSht", dependencies: ["CRiceMathSht"]),
        .executableTarget(name: "RiceMathShtExample", dependencies: ["RiceMathSht"]),
        .testTarget(
            name: "RiceMathShtTests",
            dependencies: ["RiceMathSht"],
            path: "tests/RiceMathShtTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
