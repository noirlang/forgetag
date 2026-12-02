import { api } from "./api";
import type { UpdateState, UpdateTarget } from "./types";

const UPDATE_REPO = "noirlang/forgetag";
export const UPDATE_REPO_URL = `https://github.com/${UPDATE_REPO}`;

type GitHubReleaseAsset = {
    name?: string;
    browser_download_url?: string;
};

type GitHubRelease = {
    tag_name?: string;
    html_url?: string;
    assets?: GitHubReleaseAsset[];
};

function normalizeVersion(version: string) {
    return version.trim().replace(/^v/i, "").split(/[+-]/)[0];
}

function compareVersions(left: string, right: string) {
    const leftParts = normalizeVersion(left)
        .split(".")
        .map(part => Number.parseInt(part, 10) || 0);
    const rightParts = normalizeVersion(right)
        .split(".")
        .map(part => Number.parseInt(part, 10) || 0);
    const length = Math.max(leftParts.length, rightParts.length);

    for (let index = 0; index < length; index += 1) {
        const leftPart = leftParts[index] ?? 0;
        const rightPart = rightParts[index] ?? 0;
        if (leftPart > rightPart) return 1;
        if (leftPart < rightPart) return -1;
    }

    return 0;
}

function debArch(arch: string) {
    if (arch === "x86_64") return "amd64";
    if (arch === "aarch64") return "arm64";
    return arch;
}

function windowsArch(arch: string) {
    if (arch === "x86_64") return "x64";
    if (arch === "aarch64") return "arm64";
    return arch;
}

function linuxAssetNames(version: string, target: UpdateTarget) {
    const cleanVersion = normalizeVersion(version);
    const compactName = "forgetag.appimage";
    const appImageName = `forgetag_${cleanVersion}_${debArch(target.arch)}.AppImage`;
    const debName = `forgetag_${cleanVersion}_${debArch(target.arch)}.deb`;
    const rpmName = `forgetag-${cleanVersion}-1.${target.arch}.rpm`;
    const preferred = {
        appimage: [compactName, appImageName, debName, rpmName],
        deb: [debName, compactName, appImageName, rpmName],
        rpm: [rpmName, compactName, appImageName, debName],
        dmg: [compactName, appImageName, debName, rpmName],
        msi: [compactName, appImageName, debName, rpmName],
        unknown: [compactName, appImageName, debName, rpmName],
    };

    return preferred[target.packageKind] ?? preferred.unknown;
}

function windowsAssetNames(version: string, target: UpdateTarget) {
    const cleanVersion = normalizeVersion(version);
    const arch = windowsArch(target.arch);

    return [
        "forgetag.msi",
        `forgetag_${cleanVersion}_${arch}_en-US.msi`,
        `forgetag_${cleanVersion}_${arch}.msi`,
        `forgetag-${cleanVersion}-${arch}.msi`,
        `forgetag-${cleanVersion}.msi`,
    ];
}

function releaseAssetNames(version: string, target: UpdateTarget) {
    if (target.os === "windows") return windowsAssetNames(version, target);
    if (target.os === "linux") return linuxAssetNames(version, target);
    if (target.os === "macos") return ["forgetag.dmg", `forgetag_${normalizeVersion(version)}.dmg`];
    return [];
}

function pickReleaseAsset(assets: GitHubReleaseAsset[], version: string, target: UpdateTarget) {
    const names = releaseAssetNames(version, target).map(name => name.toLowerCase());
    const exact = assets.find(asset => asset.name && names.includes(asset.name.toLowerCase()));
    if (exact) return exact;

    const hasExtension = (extension: string) =>
        assets.find(asset => asset.name?.toLowerCase().endsWith(`.${extension}`));
    const preferred = target.extension ? hasExtension(target.extension.toLowerCase()) : undefined;
    if (preferred || target.os !== "linux") return preferred ?? null;

    return hasExtension("appimage") ?? hasExtension("deb") ?? hasExtension("rpm") ?? null;
}

export async function checkForUpdate(currentVersion: string): Promise<UpdateState> {
    let latestVersion = "";
    let latestUrl = UPDATE_REPO_URL;
    let releaseAssets: GitHubReleaseAsset[] = [];

    const updateTarget = await api.updateTarget().catch(
        (): UpdateTarget => ({
            os: "linux",
            arch: "x86_64",
            packageKind: "appimage",
            extension: "AppImage",
        }),
    );

    const headers = { Accept: "application/vnd.github+json" };
    const releaseResponse = await fetch(`https://api.github.com/repos/${UPDATE_REPO}/releases/latest`, {
        headers,
    });

    if (releaseResponse.ok) {
        const release = (await releaseResponse.json()) as GitHubRelease;
        latestVersion = release.tag_name ?? "";
        latestUrl = release.html_url ?? latestUrl;
        releaseAssets = release.assets ?? [];
    } else {
        const tagResponse = await fetch(`https://api.github.com/repos/${UPDATE_REPO}/tags?per_page=1`, {
            headers,
        });
        if (!tagResponse.ok) throw new Error("GitHub update check failed.");

        const tags = (await tagResponse.json()) as Array<{ name?: string }>;
        latestVersion = tags[0]?.name ?? "";
        latestUrl = latestVersion ? `${UPDATE_REPO_URL}/releases/tag/${latestVersion}` : latestUrl;
    }

    if (!latestVersion) throw new Error("No release or tag found.");

    if (compareVersions(latestVersion, currentVersion) > 0) {
        const asset = pickReleaseAsset(releaseAssets, latestVersion, updateTarget);

        return {
            status: "available",
            version: latestVersion,
            url: asset?.browser_download_url ?? latestUrl,
            assetName: asset?.name,
        };
    }

    return {
        status: "latest",
        version: latestVersion,
        url: latestUrl,
    };
}
