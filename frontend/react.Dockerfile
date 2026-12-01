FROM alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf
RUN mkdir -p /var/app/dist
# `dist` needs to match up to the output dir from the frontend build tool.
COPY ./dist /var/app/
WORKDIR /var/app
