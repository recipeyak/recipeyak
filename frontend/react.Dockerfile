FROM alpine:3.25@sha256:deacde40308b959536d03736c06b3d40e090189155a25fe244ec5c606cf9dc2e
RUN mkdir -p /var/app/dist
# `dist` needs to match up to the output dir from the frontend build tool.
COPY ./dist /var/app/
WORKDIR /var/app
