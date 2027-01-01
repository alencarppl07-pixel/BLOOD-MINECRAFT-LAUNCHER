"""Restore the stage 1 APK package with the original timestamps and notices."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

APK = "starling-preview-0.9.4-arm64-v8a.apk"
DIGEST = "11fdd63058591dea4db43e3c3d6ddb6f07fd5b4c9feaaf2736d603be9853d039"
BASE = Path(__file__).resolve().parents[2]


def package():
    with ZipFile("android.zip") as source:
        apk = source.read(APK)
    if sha256(apk).hexdigest() != DIGEST:
        raise ValueError("Unexpected Android build")
    with ZipFile("Starling-Preview-ARM64-teste.zip", "w") as dest:
        binary = ZipInfo(APK, (2027, 1, 1, 5, 17, 10))
        binary.external_attr = 0o100644 << 16
        dest.writestr(binary, apk)
        for name, data in [
            ("LEIA-ME.txt", Path(__file__).with_name("LEIA-ME.txt").read_bytes()),
            ("SHA256SUMS", f"{DIGEST}  {APK}\n".encode("ascii")),
        ]:
            info = ZipInfo(name, (2027, 1, 1, 5, 20, 22))
            dest.writestr(info, data, compress_type=ZIP_DEFLATED)
        for name in (
            "LICENSE", "THIRD_PARTY_NOTICES.md", "LICENSES/Sunrise-PolyForm-Shield.txt",
            "LICENSES/IMPORTS", "LICENSES/MIT-Horizon.txt", "licenses/iris-features-MIT.txt",
            "licenses/create-MIT.txt",
        ):
            second = 42 if name.startswith("licenses/") else 40
            info = ZipInfo(name.replace("licenses/", "LICENSES/"), (2027, 1, 1, 4, 37, second))
            info.external_attr = 0o100600 << 16
            dest.writestr(info, (BASE / name).read_bytes(), compress_type=ZIP_DEFLATED)


if __name__ == "__main__":
    package()
