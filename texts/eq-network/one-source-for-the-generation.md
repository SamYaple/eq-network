# Give the zone session one source for its client generation

Closes #65.

**What was wrong**

Nothing a player sees. Each server type wrote the client generation by hand for every feature that goes by it (21 places in `servers.rs`), beside the wire that already names it. The values agree today, but a new server type could say two different things. `Entities`, `Doors`, `GroundObjects` and `Riders` also had a default that silently meant Titanium.

**What changes**

- `ServerType` has a `dialect()` that reads the generation from its wire. All features that go by the generation get this one.
- `Entities` has no default any more, as #65 proposes. The defaults of `Doors`, `GroundObjects` and `Riders` exist only in tests, like the one of `Tradeskills`.
- `shared::eqmac_doors` and `shared::eqmac_ground_items` are gone: `shared::doors` and `shared::ground_items` take the generation.
- `docs/adding-a-generation.md` says so in the step for a new server type. That step also named an old place for a server's generation; it is `Server::dialect` now.

Every server type gives its features the same generation as before.

**Evidence**

I read each replaced value beside its server type's wire: they are the same.

**Compatibility**

Nothing changes for a host, so there is no changelog entry.

**Tests**

New: a server type's generation, taken from its wire, is the one its protocol names (`Server::dialect`), for all five server types. The test fails when `dialect()` returns the default generation, and when `Server::dialect` names another one for TAKP.

**Checks**

On Linux (GitHub's `ubuntu-latest`) with Rust 1.99.0, at f7c5f6ab, every command listed in `AGENTS.md` passes (6,250 tests).

**Not checked**

Nothing was tried against a server.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
