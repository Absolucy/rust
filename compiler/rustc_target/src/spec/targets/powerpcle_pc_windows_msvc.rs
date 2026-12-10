use rustc_abi::Endian;

use crate::spec::{
    Arch, LinkerFlavor, Lld, PanicStrategy, StdCrate, StdSupport, Target, TargetMetadata,
    TargetOptions, base,
};

pub(crate) fn target() -> Target {
    let mut base = base::windows_msvc::opts();
    base.endian = Endian::Little;
    base.cpu = "603".into();
    base.max_atomic_width = Some(32);
    base.linker_flavor = LinkerFlavor::Msvc(Lld::Yes);
    base.linker = Some("rust-lld".into());
    base.panic_strategy = PanicStrategy::Abort;
    base.add_pre_link_args(LinkerFlavor::Msvc(Lld::No), &["/MACHINE:PPC"]);

    Target {
        llvm_target: "powerpcle-pc-windows-msvc".into(),
        metadata: TargetMetadata {
            description: Some("32-bit Little-Endian PowerPC Windows NT MSVC".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
            standard_library_support: StdSupport::from_crate(StdCrate::Alloc),
        },
        pointer_width: 32,
        data_layout: "e-m:w-p:32:32-Fi32-i64:64-n32-S128".into(),
        arch: Arch::PowerPC,
        options: TargetOptions { ..base },
    }
}
