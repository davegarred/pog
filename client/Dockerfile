FROM ubuntu:noble
WORKDIR /home/ubuntu

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --chown=ubuntu:ubuntu build/pog_client ./

ENV PORT 80

CMD ["/home/ubuntu/pog_client"]
