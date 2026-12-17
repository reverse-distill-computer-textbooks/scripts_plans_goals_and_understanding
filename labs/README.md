# Script provenance lab

The toy script describes a shared lab bench booking. A later observed scene licenses provisional defaults for earlier missing scenes. It never marks a default as observed or assumes any later scenes happened. The example observes reservation and measurement; check-in is only defaulted and cleanup and return are unresolved.

Run:

```sh
python3 labs/script_provenance.py
python3 labs/script_provenance.py --test
rustc --edition=2021 -D warnings labs/script_provenance.rs -o /tmp/script-provenance
/tmp/script-provenance
/tmp/script-provenance --test
```

The test compares every observation subset with an independent definition that asks whether there is a strictly later observation. This simple mask does not preserve event order, identities, or explicit evidence that an earlier scene was skipped. A real tracker would keep that evidence separately and revoke the default when contradicted. This is an illustration, not a reproduction of SAM or a claim that scripts are reliable witnesses.
