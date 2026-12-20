interface ImportMetaEnv {
  /** "owner/repo" on GitHub. CI sets it from github.repository. */
  readonly PUBLIC_GITHUB_REPO?: string;
}
interface ImportMeta {
  readonly env: ImportMetaEnv;
}
