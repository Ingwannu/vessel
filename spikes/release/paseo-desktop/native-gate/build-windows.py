"""Build the GPUI fixture's real NSIS and ZIP on a native MSVC runner."""

import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
RELEASE = HERE.parents[1]
TARGET = "x86_64-pc-windows-msvc"
LABEL = "1.0.0"


def invoke(args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def sdk_bin():
    root = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
    versions = sorted(
        (path for path in root.iterdir() if re.fullmatch(r"[0-9]+(?:\.[0-9]+){3}", path.name)),
        key=lambda path: tuple(map(int, path.name.split("."))), reverse=True,
    )
    for version in versions:
        candidate = version / "x64"
        if all((candidate / name).is_file() for name in ("rc.exe", "fxc.exe")):
            return candidate
    raise SystemExit("The Windows runner has no x64 SDK with rc and fxc.")


def compile_app(scratch, env):
    sdk = sdk_bin()
    workspace = REPO / "spikes/native"
    icons = scratch / "icons"
    invoke([sys.executable, "-I", RELEASE / "tools/make-icons.py",
            REPO / "docs/design/brand/vessel-mark.svg", icons, "--ico-only"])
    shutil.copyfile(icons / "vessel.ico", scratch / "vessel.ico")
    version = (RELEASE / "windows/app.rc.in").read_text(encoding="utf-8")
    for key, value in {
        "{LABEL}": LABEL, "{VERSION}": "0,1,0,0", "{PRODUCT}": "Vessel GPUI",
        "{INTERNAL}": "vessel-gpui", "{EXE}": "vessel-gpui.exe",
    }.items():
        version = version.replace(key, value)
    (scratch / "app.rc").write_text(version, encoding="utf-8")
    invoke([sdk / "rc.exe", "/nologo", "/fo", "app.res", "app.rc"], cwd=scratch)
    target_dir = scratch / "target"
    env.update({
        "CARGO_TARGET_DIR": str(target_dir),
        "GPUI_FXC_PATH": str(sdk / "fxc.exe"),
        "PATH": f"{sdk}{os.pathsep}{env['PATH']}",
        "CARGO_ENCODED_RUSTFLAGS": "\x1f".join([
            "-C", "target-feature=+crt-static", "-C", "link-arg=/SUBSYSTEM:WINDOWS",
            "-C", "link-arg=/ENTRY:mainCRTStartup", "-C", f"link-arg={scratch / 'app.res'}",
        ]),
    })
    invoke(["cargo", "build", "--locked", "--release", "--target", TARGET,
            "--package", "vessel-app", "--bin", "vessel-app", "--features", "paseo-desktop"],
           cwd=workspace, env=env)
    return target_dir / TARGET / "release/vessel-app.exe", icons


def stage(binary, products, scratch, commit):
    app = scratch / "Vessel GPUI"
    licenses = app / "licenses"
    licenses.mkdir(parents=True)
    shutil.copyfile(binary, app / "vessel-gpui.exe")
    shutil.copyfile(REPO / "LICENSE.md", app / "LICENSE.md")
    shutil.copyfile(HERE.parent / "README.txt", app / "README.txt")
    receipt = f"source_commit={commit}\nbuild_label={LABEL}\n"
    (app / "build.txt").write_bytes(receipt.encode("ascii"))
    (products / "build.txt").write_bytes(receipt.encode("ascii"))
    notices = [
        *(REPO / "spikes/native/assets/fonts").glob("*-OFL.txt"),
        *(RELEASE / "licenses").glob("gpui-*-Apache-2.0.txt"),
        *(REPO / "docs/design/agent-marks").glob("*.txt"),
    ]
    if len(notices) < 5:
        raise SystemExit("Release font and GPUI license inputs are incomplete.")
    for notice in notices:
        shutil.copyfile(notice, licenses / notice.name)
    name = f"Vessel-GPUI-{LABEL}-windows-x64"
    with zipfile.ZipFile(products / f"{name}.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        for member in sorted(app.rglob("*")):
            if member.is_file():
                archive.write(member, member.relative_to(scratch).as_posix())
    removal = scratch / "licenses.nsh"
    removal.write_text("".join(f'Delete "$INSTDIR\\licenses\\{notice.name}"\n'
                               for notice in sorted(licenses.iterdir())), encoding="utf-8")
    return app, removal, products / f"{name}-setup.exe"


def main():
    products, scratch, compiler = (Path(value).resolve() for value in sys.argv[1:])
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
    if commit != os.environ["GITHUB_SHA"]:
        raise SystemExit("The build checkout differs from the triggering commit.")
    invoke(["git", "diff", "--quiet", "HEAD", "--"], cwd=REPO)
    products.mkdir()
    scratch.mkdir()
    env = os.environ.copy()
    for name in ("VESSEL_UPDATE_KEY", "VESSEL_UPDATE_FEED", "VESSEL_UPDATE_FEED_FILE",
                 "VESSEL_UPDATE_SECRET", "VESSEL_UPDATE_CHANNEL", "RUSTFLAGS"):
        env.pop(name, None)
    env["VESSEL_BUILD_LABEL"] = LABEL
    binary, icons = compile_app(scratch, env)
    app, removal, setup = stage(binary, products, scratch, commit)
    invoke([compiler, "/V2", "/DHOSTED_X86_STUB", f"/DLABEL={LABEL}", f"/DSTAGE={app}",
            f"/DICONS={icons}",
            f"/DLICENSE_LIST={removal}", f"/DOUTFILE={setup}", HERE.parent / "installer.nsi"])
    sums = []
    for product in sorted(products.iterdir()):
        with product.open("rb") as stream:
            sums.append(f"{hashlib.file_digest(stream, 'sha256').hexdigest()}  {product.name}\n")
    (products / "SHA256SUMS").write_bytes("".join(sums).encode("ascii"))


if __name__ == "__main__":
    main()
