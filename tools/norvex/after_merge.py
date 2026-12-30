"""To be run after taking a new version of RustDesk (see NORVEX.md).

Removes the original's files for its own GitHub (automations, donations, forms), which a merge can bring back, and says what has to be
looked at by hand: tool versions our release workflow copies from the original's, and places that lost this edition's changes.
"""
import pathlib
import re
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
# flutter-build.yml runs only when another workflow calls it, and none does: it is what ours is compared with
KEEP = {"norvex-release.yml", "norvex-libraries.yml", "bridge.yml", "third-party-RustDeskTempTopMostWindow.yml", "flutter-build.yml"}
SAME = {"RUST_VERSION": "SCITER_RUST_VERSION", "LLVM_VERSION": "LLVM_VERSION", "FLUTTER_VERSION": "FLUTTER_VERSION",
        "VCPKG_COMMIT_ID": "VCPKG_COMMIT_ID"}
# (file, what it must have, what for)
OURS = [
    ("src/lib.rs", "pub mod norvex;", "the module"),
    ("src/common.rs", "crate::norvex::apply()", "our name"),
    ("src/common.rs", "crate::norvex::latest_release_url()", "where updates are looked for"),
    ("src/common.rs", "crate::norvex::is_our_repo", "where updates are accepted from"),
    ("src/updater/artifact.rs", "crate::norvex::release_files_url", "where updates are downloaded from"),
    ("src/update_metadata.rs", '"norvex-ed25519-1"', "our update key"),
    ("src/client/io_loop.rs", "crate::norvex::wallpaper::request()", "asking for the wallpaper"),
    ("src/server/connection.rs", "self.answer_norvex_wallpaper()", "sending the wallpaper"),
    ("src/flutter_ffi.rs", "crate::norvex::wallpaper::picture_of", "showing the wallpaper"),
    ("flutter/lib/desktop/pages/desktop_home_page.dart", "buildNorvexLeftPane(context)", "our main window"),
    ("flutter/lib/common/widgets/peer_card.dart", "NorvexPeerThumb(", "our cards"),
    ("src/platform/windows.rs", "crate::norvex::VERSION", "our version in Windows' list of programs"),
]
# (nothing of the original's releases may be left outside comments and tests)
NOT_OURS = re.compile(r"api\.rustdesk\.com/version|rustdesk/rustdesk/releases/download/\{")


def env_of(name):
    text = (WORKFLOWS / name).read_text(encoding="utf-8")
    return dict(re.findall(r'^  ([A-Z_]+): "([^"]*)"', text, re.M)), text


def main():
    for path in WORKFLOWS.glob("*.yml"):
        if path.name not in KEEP:
            path.unlink()
            print(f"removed {path.relative_to(ROOT)}")
    for name in ("FUNDING.yml", "pull_request_template.md", "ISSUE_TEMPLATE"):
        path = ROOT / ".github" / name
        if path.is_dir():
            shutil.rmtree(path)
        elif path.exists():
            path.unlink()
        else:
            continue
        print(f"removed {path.relative_to(ROOT)}")

    problems = []
    (ours, our_text), (theirs, their_text) = env_of("norvex-release.yml"), env_of("flutter-build.yml")
    ours.update(env_of("norvex-libraries.yml")[0])
    for mine, original in SAME.items():
        if ours.get(mine) != theirs.get(original):
            problems.append(f"norvex-release.yml or norvex-libraries.yml: {mine} is {ours.get(mine)}, and the original now uses {theirs.get(original)}")
    # the downloads of the build, by their hash (Flutter itself is only ours: the original installs it with an action)
    for digest in sorted(set(re.findall(r"\b[0-9a-f]{64}\b", our_text)) - set(re.findall(r"\b[0-9a-f]{64}\b", their_text))):
        if f'FLUTTER_SHA256: "{digest}"' in our_text:
            continue
        problems.append(f"norvex-release.yml: the original no longer downloads the file with SHA-256 {digest}")
    for name, needed, what in OURS:
        if needed not in (ROOT / name).read_text(encoding="utf-8"):
            problems.append(f"{name}: {what} was lost ({needed})")
    for path in (ROOT / "src").rglob("*.rs"):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if NOT_OURS.search(line.split("// ")[0]):
                problems.append(f"{path.relative_to(ROOT)}:{number}: uses the original's releases")
    print("\n".join(problems) or "nothing to look at")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
