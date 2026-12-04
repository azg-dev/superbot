# Code mode for the pi and dsh harnesses

Code mode: instead of one model turn per tool call, the model writes one small script that calls the tools, filters the output, and returns only the answer. Intermediate results stay in script variables, not in the chat context.

Both upstream harnesses already ship this. Nothing here reimplements it. Superbot only turns it on, behind one switch.

## Switch

Set `SUPERBOT_CODE_MODE=1` in the server environment. Default is off, so existing Bots behave as before.

| Harness | What the switch does | Upstream feature |
| --- | --- | --- |
| pi | adds `--tools +codemode` to the `pi` command | built-in `codemode` tool, QuickJS (WASM) sandbox |
| dsh | writes `<state_dir>/dsh-ptc.yml` and adds `--patch` to the `dsh` command; the patch disables `tool-registry-native` and enables `tool-registry-ptc` | PTC mode: the model sees only `run_code` plus a generated TypeScript SDK of every tool |

Claude Code and Codex are untouched.

## How each one works

pi (`packages/codemode`, `docs/codemode.md` upstream)
- The script is the body of an async function run in a QuickJS sandbox with no Node APIs, file system, network or timers.
- Tools are `tools.<name>(args)`. Also `text()`, `return`, `store()/load()`, `searchTools()`, `describeTool()`, `ALL_TOOLS`, and `models` for non-LLM models.
- First line may be `// @options: {"max_output_tokens": 2000, "timeout_ms": 60000}`.
- `codemode.mode` setting: `on` keeps other tools declared (default), `only` hides them so the model must go through scripts.

dsh (`packages/core/tool-registry-ptc`)
- Mount the PTC root and `run_code` becomes the only direct tool. Every other registered tool is `await tools.<name>(args)` with typed args and typed canonical return values.
- Runtime is `dsh-ptc-runtime-node` (Node processes, file sandbox policy applied at launch; modes `persistent-in-memory`, `per-call`, `vm-script`).
- Limits: `maxSubCallsPerMinute` (default 1024, so 2048 per run at the 2 minute default), `maxParallelSubCalls` (default 10).
- Policy, approvals and guards still run on every nested call.

## DeepSeek preset

The patch Superbot writes is exactly upstream's `apps/cli/config/examples/ptc.yml`:

```yaml
- id: tool-registry-native
  disabled: true

- id: tool-registry-ptc
  disabled: false
```

To keep a named program tool beside native tools instead, upstream documents `new PtcToolRegistry(ctx, { name, runtime })` in the PTC README. Not wired here.

## Pinned upstream (checked 2026-12-04)

- pi: https://github.com/earendil-works/pi at 153cf33133cc682c5a8cfb1c0965d36a4e82d7a0, `@earendil-works/pi-codemode` 1.8.0, depends on `quickjs-wasi` 3.6.2 (lockfile integrity sha512-FCqGtGOrMgzUiIrMNMA2YnsOxCNwo31dzqXvclXUC6xeT35NJLKXQJsvbeCTjvoFAwZgEAPg8U6+KAPDGXn8Mg==). npm latest is 3.7.0; do not float.
- dsh: https://github.com/deepseek-ai/deepseek-harness at 841f76d3c51966375ebed9b25512ebce4ac02079 (MIT).
- Both are fast-moving. Install a fixed release of each on the Proxmox box and recheck these flags after any upgrade. dsh is in developer preview.

## Supply-chain notes (light check, not an audit)

- pi's sandbox is `quickjs-wasi`, MIT, from the vercel-labs/quickjs-wasm repo (npm maintainer listed as tootallnate). Registry metadata shows signed releases. I did not scan the WASM binary or review its source.
- pi's own docs say the sandbox has no file, network, timer or Node access, and tool calls are the only capability. That makes the tool set the real attack surface: a script can do anything `bash`, `write` or `edit` can.
- pi's SECURITY.md says pi runs inside the user's trust boundary and expects a container or VM. The Proxmox LXC in `docs/proxmox.md` is that boundary.
- dsh's PTC runtime is not a QuickJS sandbox. It runs TypeScript in Node child processes and relies on dsh's file sandbox policy. Its direct deps are small (acorn, acorn-walk, birpc, workspace packages). I did not audit the rest of dsh's tree.
- Never run `npm install` for either project on a box holding credentials without reviewing the lockfile diff.

## Untested

Nothing here has run. No Rust build (no toolchain in the authoring sandbox), no pi run with `--tools +codemode`, no dsh run with the patch. Specifically unverified:
- The two small adapter edits compile (`server/src/adapters/pi.rs`, `dsh.rs`).
- dsh `--patch` accepts the file with the headless profile's row ids (matches upstream's example and the headless README, which says the profile accepts the PTC overlay).
- Superbot's event parsers still see `tool_call` events from dsh under PTC (nested calls are log-only upstream, so the UI will probably show a single `run_code` call) and from pi's `codemode`.
- The claim in the source post (2.3M to 660K tokens) is the creator's; upstream docs describe the mechanism, not that number. Measure on your own tasks.

## Try it

```sh
SUPERBOT_CODE_MODE=1 cargo run -p server    # then start a pi or dsh Bot
# or by hand:
pi --tools +codemode
dsh --profile headless --patch ./dsh-ptc.yml -- "task"
```
