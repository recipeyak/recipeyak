# CI builds the binary with mbx on the runner and copies it in, see
# build_api_rs_container in .github/workflows/infrastructure.yml.
FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd

COPY target/release/recipeyak /usr/local/bin/recipeyak

CMD ["/usr/local/bin/recipeyak", "serve"]
