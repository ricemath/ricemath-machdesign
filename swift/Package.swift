// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathMachdesign",
    products: [
        .library(name: "RiceMathMachdesign", targets: ["RiceMathMachdesign"]),
        .executable(name: "RiceMathMachdesignExample", targets: ["RiceMathMachdesignExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathMachdesign", path: "Sources/CRiceMathMachdesign"),
        .target(name: "RiceMathMachdesign", dependencies: ["CRiceMathMachdesign"]),
        .executableTarget(
            name: "RiceMathMachdesignExample",
            dependencies: ["RiceMathMachdesign"],
            path: "Sources/RiceMathMachdesignExample"
        ),
        .testTarget(
            name: "RiceMathMachdesignTests",
            dependencies: ["RiceMathMachdesign"],
            path: "tests/RiceMathMachdesignTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
