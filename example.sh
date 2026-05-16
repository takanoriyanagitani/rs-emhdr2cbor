#!/bin/bash

wsm="./rs-emhdr2cbor.wasm"

printf \
    '%s\n' \
    'Subject: Test' \
    'Date: Sun, 02 Oct 2016 07:06:22 -0700 (PDT)' \
    'Message-ID: <msg_one@example.com>' \
    'From: Sender <frm@example.com>' \
    'To: Receiver <to@example.com>' |
    wasmtime run "${wsm}" |
    base64 |
    python3 -m cbor2.tool --decode --sequence |
    jq -c
