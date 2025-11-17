#!/bin/bash

# Use this to generate a nicer repos.json from IMM's repos.json (renamed to repos_orig.json)

cat repos_orig.json | jq '[.fields.list.arrayValue.values[].stringValue]' > repos.json
