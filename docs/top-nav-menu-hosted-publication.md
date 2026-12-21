# Hosted TopNav verification publication

#533 published exactly three documentation/research-receipt files from fetched
main, without private coordinator ancestry or runtime/asset/acceptance changes:

- `docs/top-nav-menu-source-investigation.md`
- `docs/top-nav-menu-hosted-verification.md`
- `docs/top-nav-menu-hosted-verification.json`

Head: `7490d7626cfadef69536da8eb90011eac75186d1`.
Merge: `cc0960e778b819a5bd286d4690463984879364c5`.

Both first-attempt exact-head CI events succeeded:

- push:50828682347
- pull_request:50828697898

Checked/proposed/actual tree:
`56e9bbd4e0a0cb68ebbd9b9610a10bbf2279f9b2`.
Fetched-main ancestry and all three published SHA256 values were revalidated.
Only those three paths differ from the prior main checkpoint. The publication
state and source revalidation are retained in
`.git/astryx-evidence/top-nav-menu-source-e389bc76/hosted-publication/`.

Local checks: style/runtime bundles, canonical index, prerequisite queue checker,
54 planning tests, rustfmt and diff checks. Full existing native/WASM CI passed.
No inventory credit, component acceptance, new dependency installation or test
relaxation. TopNav's canonical browser failure remains unwaived. Public inventory
stays221/261, with40 outside and2,221 open details.

Subsequent compositor/paint replay research is recorded separately in
[top-nav-menu-paint-replay-investigation.md](top-nav-menu-paint-replay-investigation.md).
That follow-up is not silently included in the earlier head's CI or receipt.
