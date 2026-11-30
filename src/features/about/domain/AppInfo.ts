/**
 * What the app tells of itself in "About": its build and where it lives. Given by the shell (`app_info`);
 * the addresses are those of `Cargo.toml`, the same for every build.
 */
export interface AppInfo {
  version: string;
  /** A debug build, not one for a release. */
  debug: boolean;
  /** The public repository of the app. */
  repoUrl: string;
  /** The site of the app. */
  siteUrl: string;
  contactEmail: string;
}

/** The pages of the app the section leads to. */
export interface AppLinks {
  /** Where bugs are reported - the issues of the repository. */
  issues: string;
  /** The privacy policy - a page of the site. */
  privacyPolicy: string;
  /** "Support the project" - a page of the site. */
  support: string;
  /**
   * The libraries of the app and their licences - the file of the release of this version. A debug build
   * has no release of its own: the link leads nowhere.
   */
  licenses: string;
}

const withoutSlash = (url: string) => url.replace(/\/+$/, "");

export function appLinks(info: AppInfo): AppLinks {
  const repo = withoutSlash(info.repoUrl);
  const site = withoutSlash(info.siteUrl);
  const version = info.version;
  return {
    issues: `${repo}/issues`,
    privacyPolicy: `${site}/privacy`,
    support: `${site}/donate`,
    licenses: `${repo}/releases/download/v${version}/resync-${version}-THIRD_PARTY_LICENSES.txt`,
  };
}

/** The version as the person sees it: a debug build says so. */
export function versionShown(info: AppInfo): string {
  return info.debug ? `${info.version}-debug` : info.version;
}

/** An address as it reads - with no scheme and no trailing slash: `github.com/…`. */
export function addressShown(url: string): string {
  return withoutSlash(url.replace(/^[a-z]+:\/\//i, ""));
}
