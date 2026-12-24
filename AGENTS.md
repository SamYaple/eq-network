# Contributing to eq-network with a coding agent

This is what a pull request needs before we merge it. It is written for coding
agents and holds for people too. Read all of it before you write code, then the
linked page for the part you change.

In short: send and understand what that server's original client does, or differ on
purpose and say so, with a test that catches the change being undone.

## Before you start

- Look through the open pull requests and issues for the same work.
- A fix with a clear cause can go straight to a pull request. Open an issue
  first for a breaking change to the public API, a new dependency, a new feature
  the session offers, or a change across many modules, unless a maintainer asked
  for it.
- Several programs build on this library, [eq-client](https://github.com/eq-p99-tools/eq-client)
  among them. It knows no engine and no user interface, and does not store
  credentials.

## Set up

You need Rust 1.99.0 with Clippy and rustfmt, and nothing else:

```console
rustup toolchain install 1.99.0 --profile minimal -c clippy,rustfmt
cargo +1.99.0 test --workspace --all-targets
```

Always name the toolchain, since another version has other lints. `Cargo.lock` is
ignored on purpose: the programs that use the library own theirs.

Do not connect an agent-driven or scripted client to a public server to test a
change. Use a server you run yourself, such as a local EQEmu, and otherwise say
that the change was not tried live.

## Where a change goes

[ARCHITECTURE.md](ARCHITECTURE.md#where-a-change-goes) has the table. In short:

| Crate | What it owns |
| --- | --- |
| `eq-network-transport` | Reliability, order, pacing and time on the wire |
| `eq-network-login` | Login packets, their encryption and the server list |
| `eq-network-game` | Values into bytes and bytes into values, with no session |
| `eq-network` | When to send and what an answer means, in one `Feature` for each part of the game |

Four kinds of difference have four places, and code asks them by name:

| Question | Place |
| --- | --- |
| What does this generation of the client program do? | `GameDialect` and `Wire` |
| How does this server behave? | A rule in `eq-network-game/src/server_rules.rs`, answered in every server's file |
| Is the feature offered on this server type? | `ServerType` in `session/servers.rs` |
| How does the feature work? | The `Feature`, the same for every server type |

Never compare a `GameDialect` or `ServerProtocol` with one variant. Match all of
them, or write a named predicate that does.

## How the session must behave

1. **The original client is the reference.** Titanium for P99 and EQEmu, the
   TAKP client for Quarm and TAKP. Send what it sends, in its order and at its
   pace, and nothing it would not.
2. **Every claim says what it rests on.** Name it in the pull request and at the
   code: an address in the original program, a function in the server's source, or
   what you watched, on which client and server. A server rule carries this as its
   `Basis`: `source`, `program`, `watched`, `decided`, `assumed` or `unused`.
   `decided` is only for a maintainer's decision. EQEmu's source is no evidence for
   P99, whose source is not public: a rule P99 borrows is
   `assumed(EQEMU.rule.value, "as on EQEmu")`.
3. **Leave what you have not read alone.** If you checked one generation or server,
   keep the others as they are and say so.
4. **Don't withhold a feature on a server only because nobody has tried it there.**
   Offer it when you know how that server handles it, and say that it is unchecked.
5. **One general rule in one place.** Find the rule that is wrong and correct it. We
   turn down a second special case beside a first, a flag that a later step checks
   to undo an earlier one, and the same condition repeated in several features.
6. **Decoders never guess and never panic.** Read a record through `read::` and a
   table through `get`, and return an error for bytes that can't be read. The session
   tells the host of a game message it could not read or use as a `Gap`; never drop one
   in silence. Keep unknown values that help a diagnosis.
7. **Each fact has one owner.** Shared state is an `Owned` field of `World` that only
   its feature writes. A feature names every message it takes in `hears`.
8. **Sent is not accepted.** A request holds what it uses until the answer settles
   it. If the server may stay silent, the wait is a `WaitedRequest` with a limit, not a
   timer of its own. A late answer settles its own request and nothing newer. The
   session never sends a request again by itself, and `Unconfirmed` is neither a yes nor
   leave to retry. See
   [requests waiting for an answer](API-CONTRACT.md#requests-waiting-for-an-answer).
9. **Think through every end.** Dying, zoning, camping, a lost link and a second
   request before the first is answered each need a defined result.
10. **Refusals are typed.** The host gets a reason it can act on and never has to
    parse a sentence.
11. **No quiet advantage.** Something faster or more able than the original client is
    an option that starts off, behind `Capability::GameplayDepartures`.

## Code

- Follow the module you are in. Look for an existing helper before you write one,
  and leave no old path beside the new one.
- `unsafe` is forbidden and Clippy's pedantic lints are errors. Fix the code before
  you think of an `#[allow]` or `#[expect]`, and give the reason if you need one.
- Use named structs and enums, not bare tuples, flags or opcodes.
- Public items need rustdoc, with their errors where they have any.
- A new variant of an exhaustive enum and a new required field break the programs that
  use the library. Do it when it is right, not in passing, and add a **Breaking:** line
  to the changelog that says what a host must change. Don't add `#[non_exhaustive]` to
  avoid one: that is a break too. See [public API evolution](API-CONTRACT.md#public-api-evolution).
- A comment says what the rule is and what it rests on, in plain words. It does not
  tell the history of the change or repeat the code.
- Labels such as `6.489` or `eq-abcd` in comments belong to the maintainers' own lists.
  Don't add any.

## Tests

- **Prove each test.** Break the rule, see the test fail for the right reason while its
  neighbours pass, then restore it and run once more. Do this for each branch your change
  adds or alters. Reviewers do the same, and a rule no test holds comes back to you.
- A bug fix needs a test that fails with the old behaviour. An error because a new
  function is missing is not such a failure.
- Test a codec with exact bytes: a record of the right length, a short one, a long one
  and values out of range. Test a feature through its public steps with
  `feature::testing`, and check the events in the order the host gets them, not only the
  last state. What follows from one message may reach the host in a later frame.
- Test loss, pacing and time limits with the simulated link and clock of `bad_link`. Try
  a quiet stretch in which only one side speaks as well as one in which both do.
- Cover the late answer, no answer, a refusal, and a zone change while a request waits.
- Check every server type the change can reach, and that the others still send the same.
- Pass the time in; don't sleep to wait for it.
- Packets in tests are made up. The only recorded ones are the scrubbed clips of
  [`eq-network-replay`](crates/eq-network-replay/README.md). If a clip's `.expected` file
  changes, explain each difference.
- Do not weaken, delete or ignore a test to get a pass. If its rule changed, say so in
  the pull request.

Some tests hold documents and tables to the code. When one fails, bring both sides
together in the same pull request:

| Test | What it holds |
| --- | --- |
| `session/zone/readme_tests.rs` | README's table of what each server type offers |
| `servers/rule_table_tests.rs` | [docs/api/server-rules.md](docs/api/server-rules.md), written from the rules. After a change that is meant, run this one test with `EQ_WRITE_DOCS=1`, read the diff, and run it again with the variable unset |
| `server_rules/tests.rs` | Every rule has its evidence and every server answers it |
| `session/coverage/tests.rs` | The list of messages each generation's servers send, and what we read of them |
| `session/zone/hears_tests.rs` | What each feature says it hears and what it reads |
| `tests/exhaustive_checks.rs` | No comparison with a single generation or server type |

## Checks to run

The automatic checks cover only the format and the dependency policy, and on a first
pull request they wait for a maintainer. **You run the rest**, on the last commit you
push. Both the default build and `--all-features` count:

```console
cargo +1.99.0 fmt --all -- --check
cargo +1.99.0 clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.99.0 clippy --workspace --all-targets -- -D warnings
cargo +1.99.0 test --workspace --all-targets
cargo +1.99.0 test --workspace --all-targets --all-features
cargo +1.99.0 test --workspace --doc --all-features
CUSTOM_LIBFUZZER_PATH=./libfuzzer.a cargo +1.99.0 check --manifest-path fuzz/Cargo.toml
RUSTDOCFLAGS="-D warnings" cargo +1.99.0 doc --workspace --all-features --no-deps
RUSTDOCFLAGS="-D warnings" cargo +1.99.0 doc --workspace --no-deps
```

`pwsh -NoProfile -File contrib/check.ps1 -Test` runs the same list on any system with
PowerShell 7. The pre-push hook in `.githooks` needs PowerShell too. The fuzz line only
compiles the targets and runs none. If you touch a dependency, also run
`cargo deny check`.

## Documents and changelog

- A new or changed command, event or rule is described in its page under
  [docs/api](docs/api), in the same pull request. `API-CONTRACT.md` holds only what every
  host must follow. Read the page again at the end: it must describe the last version of
  your change.
- A change a program that uses the library can notice needs one file in `changelog.d/`, as
  its [README](changelog.d/README.md) describes. Do not edit `CHANGELOG.md` or raise a
  version.

## Changes that also need eq-client

If players see the change only with work in eq-client, open that pull request too and
link the two. This one is merged first, then the client moves its pin. Say here what the
client must do, above all if a client that takes the new version without that work would
behave worse. Before you ask for a review of a public API change, build eq-client against
your checkout, with a `[patch]` section in its `Cargo.toml` that you do not commit.

## The pull request

Make one topic complete: code, tests, documents and changelog together. Leave out
unrelated clean-ups, formatting and dependency updates. Keep it a draft until the checks
pass.

The title says what changes for the player or the host, as in "Let a container be dropped
on the ground with what it holds". The description is short and in plain words:

1. **What was wrong**, and the cause.
2. **What changes** on each server type, and what stays as it was.
3. **Evidence** for how the original client or the server behaves, and what is inferred.
4. **Compatibility**: what a host must change, or that nothing breaks.
5. **Tests**: what is new, and which broken versions they caught.
6. **Checks**: the commands you ran, on which system and commit, with the result.
7. **Not checked**: anything you did not run or see, such as a live server, with short
   steps for whoever tries it.

Only write what you did. "Not run" is a fine answer; a claim that turns out not to hold is
the quickest way to lose a review. A maintainer squash-merges. When you answer a review,
push the change to the same branch, and correct the description if it no longer fits.

## Never commit or post

- Packet captures, session logs, or bytes copied out of them, other than a clip cut with
  `eq-clip`. Read a new clip yourself before you commit it.
- Account, character and other players' names, chat, passwords, tokens or addresses.
- Files or text of the game.
- Code copied from an EverQuest server, or decompiled code. EQEmu and its relatives are
  GPL and this library is MIT: read how they behave, then write your own.
- Details of a server's login protection or cheat detection, or ways round them. Report a
  vulnerability as [SECURITY.md](SECURITY.md) says.
- Your own machine's paths, or links to agent sessions and chats, also in commit messages.
