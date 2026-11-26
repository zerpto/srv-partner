# Zerpto partner

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `partner`: business partners, the customers you sell to and the vendors you buy from (customers and vendors REST API, gRPC lookups and events). HTTP `4005`, gRPC `5005`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3005`): a placeholder page, which `web.app` shows once the extension is registered in IAM and enabled. The backend serves the extension's `manifest.yaml`, kept at the root of this repository. See its [README](federation/README.md) |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend. It starts from two shared base images (see `infra.container` in the
monorepo): `ghcr.io/zerpto/baseimg-builder` for the build stages (toolchains, build settings and shared caches) and
`ghcr.io/zerpto/baseimg-runtime` for the final image (runtime packages, Node, the `node` user). The Dockerfile pulls
version `0.1.1` of both from the registry. Build with the [Makefile](Makefile) from the root of this repository:

```sh
make build-dev     # fast build (no LTO) for development and testing: zerpto/partner:dev
make build-prod    # release build (fat LTO, size): zerpto/partner:<version> (scripts/version.py)
make help          # the targets and variables
```

While the contracts and `web.ui` are unstable, `service/Cargo.toml` has `zerpto-proto` as a local path
(`../../contract.proto/crate`) and `federation/package.json` has `@zerpto/ui` as `link:../../web.ui`, so the two targets
get them differently (temporary; see the Dockerfile header):

- `build-dev` passes the checkouts as named build contexts: `contract.proto` (`CONTRACT_PROTO_DIR`, default
  `../contract.proto`) and `web.ui` (`WEB_UI_DIR`, default `../web.ui`; only its `package.json` and `src/` are used).
  `service/Cargo.lock` and `federation/pnpm-lock.yaml` must have the local sources (the image builds with `--locked`
  and `--frozen-lockfile`): after the contracts' crate version or dependencies change, run `cargo update --workspace`
  in `service/`, and `pnpm install` in `federation/` for the UI.
- `build-prod` needs no local checkout. With `PROTO_SOURCE=git` the build rewrites the dependency to the GitHub tag
  `PROTO_TAG` (default: the tag in the commented git line of `service/Cargo.toml`, now `v0.1.2`) with
  `scripts/proto-git.sh`, which keeps every other locked package (the build fails if anything but `zerpto-proto` would
  change). **`v0.1.2` is too old for this service** (no `GetCustomerResponse.customer`, no invoicing
  `OpenDocuments`): cut a newer `contract.proto` tag and pass it as `PROTO_TAG`, or update the commented line. The
  image is tagged with the repository version (`scripts/version.py`); override it with `IMAGE_TAG`.
- `build-prod` also takes `@zerpto/ui` from GitHub: `UI_SOURCE=git` and `UI_TAG` (default `v0.1.1`) make
  `scripts/ui-git.sh` rewrite the dependency and run `pnpm install --lockfile-only` for it. That tag must be pushed to
  the `web-ui` repository and contain the document page kit (`DocumentPage`, `FlowBar`), otherwise the build fails;
  tag `web.ui` first.

The release workflow does not set `PROTO_SOURCE=git` yet, so its image build fails while the dependency is a local path.
The CI workflow does not check `contract.proto` out either, so its clippy and test jobs fail for the same reason.

The packages are private, so log in to the registry once (`docker login ghcr.io` with a token that can read packages).
To build on local bases instead, build them from `infra.container` (`docker buildx bake`, tagged `:dev`) and pass
`--build-arg BUILDER_IMAGE=zerpto/baseimg-builder:dev --build-arg RUNTIME_IMAGE=zerpto/baseimg-runtime:dev`.

| Build argument | Default | |
| --- | --- | --- |
| `PRODUCTION` | `false` | `true`: fully optimised binary (fat LTO, size), slower to compile. Leave it off for development and testing |
| `BUILDER_IMAGE` | `ghcr.io/zerpto/baseimg-builder:0.1.1` | The base image of the build stages |
| `RUNTIME_IMAGE` | `ghcr.io/zerpto/baseimg-runtime:0.1.1` | The base image of the final image |
| `BUILD_SHA` | | Commit id, compiled into the app's version and the Sentry release |
| `HTTP_PORT`, `GRPC_PORT`, `FRONTEND_PORT` | `80`, `50051`, `3030` | The image's default ports |

The ports can also be changed without a rebuild, when the container starts: set `PORT`, `GRPC_PORT` or
`FRONTEND_PORT` (for example `docker run -e PORT=4100 -p 4100:4100 …`).

The [Dockerfile](Dockerfile), [docker/](docker) and [Dockerfile.dockerignore](Dockerfile.dockerignore) are the same in
every service except the values under "The service" at the top of the Dockerfile (`SERVICE` and the three ports):
copy them to a new service and change those.

Downloads and compiled Rust dependencies are kept in BuildKit caches shared with the other services on the same
builder, so only what changed is fetched and compiled.

Cargo downloads `srv-core` at the tag in `service/Cargo.toml`; `zerpto-proto` and
`web-ui` come as described above. For private repositories, pass
`--secret id=GIT_AUTH_TOKEN`. The build uses `--locked` and `--frozen-lockfile`, so commit `service/Cargo.lock` and
`federation/pnpm-lock.yaml` up to date. It serves HTTP on 4005, gRPC on 5005 and the frontend on 3005. Postgres, Redis
and NATS run outside the container. Settings come from environment variables; those without a default are in
[service/config/production.yaml](service/config/production.yaml). Also set `EXTENSION_URL` to the frontend's public
address. The backend calls IAM over gRPC: set `IAM_GRPC_URL`.

Merging the Set Version pull request (see "Commits and versions") and publishing the draft release it leaves, or publishing a GitHub release by hand with a version tag (`v1.2.3`), builds the optimised image (`PRODUCTION=true`) for
`linux/amd64` and `linux/arm64` and pushes it as `ghcr.io/<owner>/partner`, tagged `1.2.3`, `1.2` and `latest`
([release-build.yaml](.github/workflows/release-build.yaml)). It needs:

- the repository secret `REPO_READ_TOKEN`, a token that can read `srv-core`, `contract-proto`, `web-ui`;
- read access to the packages `baseimg-builder` and `baseimg-runtime` (published by `infra.container`), granted in
  each package's settings;
- optionally the repository variable `BASE_IMAGE_TAG` to pin the base images to a version (default `0.1.1`).

The image layers are cached in the registry (`ghcr.io/<owner>/partner-buildcache` (one tag per architecture)), so no run has to warm a cache
first. The build can also be started by hand on a tag (Actions → Build Docker Image → Run workflow).

## Commits and versions

The repository has one version, in `federation/package.json`, `service/Cargo.toml`, `service/migration/Cargo.toml` and
`service/Cargo.lock` and `manifest.yaml`. `python3 scripts/version.py set 0.2.0` writes all of
them and `python3 scripts/version.py check` fails if they differ.

On GitHub, run the workflow [Set Version](.github/workflows/version.yaml) with the new version: it opens a pull
request on `main` from `release/v<version>`. Merging it makes [Tag Version](.github/workflows/tag.yaml) push the tag
`v<version>`. It also creates a draft GitHub release (generated notes; a version such as `0.2.0-rc.1` is marked as a pre-release). Publishing the draft starts [release-build.yaml](.github/workflows/release-build.yaml), which builds and publishes the image. The repository setting "Allow GitHub
Actions to create and approve pull requests" must be on, and CI does not start on that pull request by itself (close
and reopen it).
