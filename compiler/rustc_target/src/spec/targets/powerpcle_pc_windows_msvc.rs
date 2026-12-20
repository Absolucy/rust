use rustc_abi::Endian;

use crate::spec::{
    Arch, LinkerFlavor, Lld, StdCrate, StdSupport, Target, TargetMetadata, TargetOptions, base,
};

pub(crate) fn target() -> Target {
    let mut base = base::windows_msvc::opts();
    base.endian = Endian::Little;
    base.cpu = "603".into();
    base.max_atomic_width = Some(32);
    // use TlsAlloc instead of LLVM's native Windows TLS lowering
    base.has_thread_local = false;
    // Allow cdylib (.dll/.sys/.cpl) while keeping libstd rlib-only so stage1
    // library builds do not try to link std.dll without Windows import libs.
    base.only_cdylib = true;
    base.linker_flavor = LinkerFlavor::Msvc(Lld::Yes);
    base.linker = Some("rust-lld".into());
    base.add_pre_link_args(LinkerFlavor::Msvc(Lld::No), &["/MACHINE:PPC"]);

    Target {
        llvm_target: "powerpcle-pc-windows-msvc".into(),
        metadata: TargetMetadata {
            description: Some("32-bit Little-Endian PowerPC Windows NT MSVC".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
            standard_library_support: StdSupport::from_crate(StdCrate::Std),
        },
        pointer_width: 32,
        data_layout: "e-m:w-p:32:32-Fi32-i64:64-n32-S128".into(),
        arch: Arch::PowerPC,
        options: TargetOptions { ..base },
    }
}
