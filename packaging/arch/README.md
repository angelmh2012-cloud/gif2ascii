# Arch Linux / AUR packaging

Two packages are provided:

| Folder | AUR name | Builds from |
|--------|----------|-------------|
| `PKGBUILD` (this folder) | `gif2ascii` | the tagged release `vX.Y.Z` |
| `gif2ascii-git/` | `gif2ascii-git` | latest `main` |

## Try a PKGBUILD locally (no AUR account needed)

```sh
cd packaging/arch/gif2ascii-git
makepkg -si          # builds and installs with pacman
```

## Publish to the AUR (once)

1. Create an account at <https://aur.archlinux.org> and add your SSH public key to it.
2. `git clone ssh://aur@aur.archlinux.org/gif2ascii.git` (it is created on first push).
3. Copy `PKGBUILD` there, run `updpkgsums && makepkg --printsrcinfo > .SRCINFO`, commit and push.
4. Same for `gif2ascii-git` with the files in `gif2ascii-git/`.

After that, `yay -S gif2ascii` (or `paru -S gif2ascii`) works for everyone.

## Automatic updates on every release

The `aur` job of `.github/workflows/release.yml` updates the `gif2ascii` AUR package whenever you push a `vX.Y.Z` tag.
It is off by default. To enable it, add the repository secrets `AUR_SSH_PRIVATE_KEY` (a key registered in your AUR account),
`AUR_USERNAME` and `AUR_EMAIL`, and the repository variable `PUBLISH_AUR` = `true` (Settings → Secrets and variables → Actions).
