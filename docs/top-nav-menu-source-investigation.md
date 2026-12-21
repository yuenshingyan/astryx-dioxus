# TopNavMenu source investigation on verified main

Base: public main `e389bc763e93217eb4245e162ea0aec64959f16d`.
Implementation worktree branch: `feat/top-nav-menu-source-acceptance-publish`.
No production code, existing acceptance script, reference, comparator, geometry,
threshold, budget or canonical requirement changed. No new merge is authorized
by these diagnostics. Main remains **221/261, 40 outside, 2,221 open details**.

## Current results

The original enclosing `top_nav_menu_closure` again fails exactly20 Core-dark/open
Home-corner pixels, first(113,8), expected38/38/41/255 versus actual40/40/43/255.
Its controller and compiled interaction assertions passed before that failure.
A separate diagnostic retained all six light/dark closed/open/row-hover frames.
Dark row-hover also retains20; light states and dark closed remain within the
original comparator. No assertion or allowance was transferred from Showcase.

Direct observations confirm Home and four ancestor layouts/states/pseudo styles
match. Home is not hovered, active, focused, focus-visible or targeted. The only
Home computed-style difference is zero-duration transition-property all/none,
already ruled out by older equal-none controls. Current popup root is flex/auto
versus reference block/visible; testing source-like block/visible did not remove
Home20 and introduced unrelated popup differences. No production version retained.
A scoped light-DOM reference instead of Shadow DOM also retained exactly20.
That renderer-context hypothesis was not declared a fix or applied to acceptance.

Passive CDP DOM snapshots retained all12 captures unfiltered. Home bounds,
offset/client/scroll rectangles, paint-order number and non-stacking status match
between reference/port and closed/open. The headless LayerTree domain supplied no
layer events: layer offsets/paint-command records were unavailable, not invented.
There is no justified production repair from these observations. An independent
read-only reviewer likewise found no source-proven root cause.

The original source confirms a separate popover wrapper/menu container, unlike
the port's shared native NavHeadingMenu root. That remains a structural lead, not
proof of a regression or permission to reorganize ownership without review.

## Preserved evidence

Coordinator artifact directory:
`.git/astryx-evidence/top-nav-menu-source-e389bc76/`.

It contains baseline closure failure; all six-frame ancestor/control logs;
source-verified TopNav/TopNavItem/TopNavHeading/TopNavMenu/reset files; independent
static review; all raw DOM snapshots/layer-event captures; corrected node summary
and an evidence SHA256 manifest. A first analysis summary treated CDP's-1 empty
string index as a Python negative index; that summary is retained but superseded
by `paint-node-summary-corrected.json`. Raw protocol data was never changed.

The diagnostic browser program is archived there, not left in `tests/` where a
future suite selector might confuse diagnostic completion with acceptance.
Its result explicitly means diagnostics completed, not zero raster differences.
All source/reproduction work used the main-based worktree, not private runtime.
No old queue outcome, report, worktree registration or hold was rewritten.

## Historical recommendation (superseded)

The installed browser subsequently executed Meta's hosted build of the exact pin.
No dependency installation was needed. See
[top-nav-menu-hosted-verification.md](top-nav-menu-hosted-verification.md) for the
actual source-runtime results and preserved verification limits. The earlier
recommendation below is retained as historical reasoning, not a pending request.

The hand-written HTML reference and port still differ in paint without an
identified implementation defect. Direct execution of the actual pinned React /
StyleX implementation is the next stronger reference, rather than another guessed
CSS change or a tolerance increase. Building that renderer needs its JavaScript
reference dependencies in an isolated workspace. No dependency has been installed;
project policy requires explicit approval first. Rust library dependencies would
remain unchanged.

No new Rust tests/full CI or physical-device/speech/hydration acceptance were run
for this read-only/diagnostic phase. No inventory or requirement credit is claimed.
