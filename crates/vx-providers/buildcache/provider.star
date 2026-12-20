load("@vx//stdlib:rez.star", "rez_bundle_source")

load("@vx//stdlib:system_install.star", "cross_platform_install")
# provider.star - buildcache (MSVC-friendly Compiler Cache) provider
#
# buildcache is a compiler cache with excellent MSVC support,
# making it ideal for Windows development with Visual Studio.
#
# Supported compilers:
# - MSVC (cl.exe) - Best support
# - GCC
# - Clang
# - NVIDIA nvcc

load("@vx//stdlib:provider.star",
     "runtime_def", "github_permissions", "fetch_versions_from_api",
     "path_fns", "post_extract_flatten")
load("@vx//stdlib:env.star",    "env_prepend")

# ---------------------------------------------------------------------------
# Provider metadata
# ---------------------------------------------------------------------------
name        = "buildcache"
description = "buildcache - Compiler Cache with excellent MSVC support"
homepage    = "https://gitlab.com/bits-n-bites/buildcache"
repository  = "https://gitlab.com/bits-n-bites/buildcache"
license     = "Zlib"
ecosystem   = "devtools"
aliases     = ["msvc-cache", "visual-studio-cache"]

# ---------------------------------------------------------------------------
# Runtime definitions
# ---------------------------------------------------------------------------

runtimes = [
    runtime_def("buildcache",
        aliases         = ["msvc-cache", "visual-studio-cache"],
        version_pattern = "BuildCache version",
    ),
]

# ---------------------------------------------------------------------------
# Permissions
# ---------------------------------------------------------------------------

permissions = github_permissions(extra_hosts = ["gitlab.com"])

# ---------------------------------------------------------------------------
# fetch_versions
# ---------------------------------------------------------------------------

# buildcache moved from GitHub (mbitsnbites/buildcache, now deleted) to
# GitLab (bits-n-bites/buildcache). Fetch tags from the GitLab releases API,
# whose `name` field is a plain `vX.Y.Z` tag understood by github_tags.
_fetch_tags = fetch_versions_from_api(
    "https://gitlab.com/api/v4/projects/bits-n-bites%2Fbuildcache/repository/tags?per_page=100",
    "github_tags",
)

def fetch_versions(ctx):
    descriptor = _fetch_tags(ctx)
    descriptor["version_filter"] = "numeric"
    return descriptor

# ---------------------------------------------------------------------------
# Platform helpers
# buildcache release assets are published per-OS. Up to 0.31.x Linux was a
# single buildcache-linux.tar.gz; 0.32+ split it into amd64/arm64 archives.
# ---------------------------------------------------------------------------

def _buildcache_asset(ctx, version):
    os = ctx.platform.os
    if os == "windows":
        return "buildcache-windows.zip"
    if os == "macos":
        return "buildcache-macos.zip"
    if os == "linux":
        if ctx.platform.arch == "arm64":
            return "buildcache-linux-arm64.tar.gz"
        return "buildcache-linux-amd64.tar.gz" if _uses_split_linux(version) else "buildcache-linux.tar.gz"
    return None

def _uses_split_linux(version):
    parts = version.split(".")
    if len(parts) < 2 or not parts[0].isdigit() or not parts[1].isdigit():
        return False
    major = int(parts[0])
    minor = int(parts[1])
    return major > 0 or (major == 0 and minor >= 32)

# ---------------------------------------------------------------------------
# download_url
# ---------------------------------------------------------------------------

_GITLAB_RELEASES = "https://gitlab.com/bits-n-bites/buildcache/-/releases"

def download_url(ctx, version):
    asset = _buildcache_asset(ctx, version)
    if not asset:
        return None
    tag = version if version.startswith("v") else "v" + version
    return _GITLAB_RELEASES + "/" + tag + "/downloads/" + asset

# ---------------------------------------------------------------------------
# Layout + path functions
# ---------------------------------------------------------------------------

def install_layout(ctx, _version):
    exe = "buildcache.exe" if ctx.platform.os == "windows" else "buildcache"
    return {
        "type":             "archive",
        "strip_prefix":     "",
        "executable_paths": ["bin/" + exe, exe, "buildcache"],
    }

paths      = path_fns("buildcache")
store_root = paths["store_root"]
post_extract = post_extract_flatten(pattern = "buildcache")

def get_execute_path(ctx, _version):
    exe = "buildcache.exe" if ctx.platform.os == "windows" else "buildcache"
    return ctx.install_dir + "/bin/" + exe

# ---------------------------------------------------------------------------
# post_install — usage instructions
# ---------------------------------------------------------------------------

def post_install(_ctx, _version):
    return """
buildcache installed successfully!

Quick Start:
  vx buildcache -s          # Show cache statistics
  vx buildcache -m 20000000000  # Set max cache size to 20GB (in bytes)
  vx buildcache -C          # Clear cache

MSVC / Visual Studio Usage:
  # Method 1: Use as compiler launcher in CMake
  cmake -DCMAKE_C_COMPILER_LAUNCHER=buildcache \\
        -DCMAKE_CXX_COMPILER_LAUNCHER=buildcache \\
        -B build

  # Method 2: Use as compiler wrapper
  set(CMAKE_C_COMPILER "buildcache cl")
  set(CMAKE_CXX_COMPILER "buildcache cl")

GCC/Clang Usage:
  export CC="buildcache gcc"
  export CXX="buildcache g++"

Environment Variables:
  BUILDCACHE_MAX_CACHE_SIZE - Max cache size in bytes
  BUILDCACHE_DIR - Cache directory
  BUILDCACHE_DEBUG - Enable debug logging
"""

def environment(ctx, _version):
    return [
        env_prepend("PATH", ctx.install_dir + "/bin"),
        env_prepend("PATH", ctx.install_dir),
    ]

system_install = cross_platform_install(
    windows = "buildcache",
    macos   = "buildcache",
    linux   = "buildcache",
)
# ---------------------------------------------------------------------------
# Rez Next SDK provider descriptor
#
# The descriptor is ready for the provider's immutable Rez bundle release.
# Existing provider installation remains authoritative until that release is
# published, keeping migration independent from bundle publication order.
# ---------------------------------------------------------------------------

_REZ_SDK = rez_bundle_source(
    "vx-org",
    "vx-rez-packages",
    "buildcache",
    published = False,
)
rez_fetch_versions = _REZ_SDK["fetch_versions"]
rez_download_url = _REZ_SDK["download_url"]
rez_install_layout = _REZ_SDK["install_layout"]
rez_bundle = _REZ_SDK["rez_bundle"]