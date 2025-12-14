// swift-tools-version:5.5
import PackageDescription

let package = Package(
    name: "Controller",
    platforms: [
        .macOS(.v12)
    ],
    products: [
        .executable(name: "Controller", targets: ["Controller"]),
    ],
    dependencies: [],
    targets: [
        .target(
            name: "CoreBridge",
            dependencies: [],
            path: "Sources/CoreBridge",
            linkerSettings: [
                .unsafeFlags(["-Llibs", "-lcore"])
            ]
        ),
        .executableTarget(
            name: "Controller",
            dependencies: ["CoreBridge"],
            path: "Sources/Controller"
        ),
    ]
)
