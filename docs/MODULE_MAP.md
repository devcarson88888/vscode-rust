# Module map — TypeScript source → Rust translation

Source tree: `C:\vscode-1.150.0\src\vs\base\common`
Port strategy: one Rust file per TypeScript file, same module path, original
names preserved where Rust naming allows.

## Progress

- Total files: **157**
- Total lines: **49,972**
- Translated: **17** files / **2,229** lines (4.5%)

## Full inventory

Status: **DONE** = translated in batch 1; **TODO** = not yet ported.
Line counts are from VS Code 1.150 source (excluding `.d.ts`).

| TypeScript source | Lines | Status |
| --- | --: | --- |
| actions.ts | 316 | TODO |
| arrays.ts | 956 | TODO |
| arraysFind.ts | 226 | TODO |
| assert.ts | 89 | DONE |
| async.ts | 2752 | TODO |
| buffer.ts | 582 | TODO |
| cache.ts | 153 | TODO |
| cancellation.ts | 276 | TODO |
| charCode.ts | 450 | DONE |
| codicons.ts | 66 | TODO |
| codiconsLibrary.ts | 782 | TODO |
| codiconsMetadata.ts | 672 | TODO |
| codiconsUtil.ts | 28 | TODO |
| collections.ts | 176 | TODO |
| color.ts | 942 | TODO |
| comparers.ts | 356 | TODO |
| console.ts | 144 | TODO |
| controlFlow.ts | 69 | DONE |
| dataTransfer.ts | 198 | TODO |
| date.ts | 342 | TODO |
| decorators.ts | 131 | TODO |
| decorators/cancelPreviousCalls.ts | 168 | TODO |
| defaultAccount.ts | 158 | TODO |
| desktopEnvironmentInfo.ts | 101 | TODO |
| diff/diff.ts | 1385 | TODO |
| diff/diffChange.ts | 60 | TODO |
| editArcTracker.ts | 365 | TODO |
| envfile.ts | 100 | TODO |
| equals.ts | 206 | TODO |
| errorMessage.ts | 113 | TODO |
| errors.ts | 357 | DONE |
| event.ts | 1991 | TODO |
| extpath.ts | 433 | TODO |
| filters.ts | 1030 | TODO |
| functional.ts | 32 | DONE |
| fuzzyScorer.ts | 993 | TODO |
| glob.ts | 1466 | TODO |
| hash.ts | 361 | TODO |
| hierarchicalKind.ts | 31 | DONE |
| history.ts | 298 | TODO |
| hotReload.ts | 119 | TODO |
| hotReloadHelpers.ts | 52 | TODO |
| htmlContent.ts | 366 | TODO |
| iconLabels.ts | 120 | TODO |
| idGenerator.ts | 20 | DONE |
| image.ts | 174 | TODO |
| ime.ts | 36 | TODO |
| iterator.ts | 194 | TODO |
| json.ts | 1344 | TODO |
| jsonEdit.ts | 183 | TODO |
| jsonErrorMessages.ts | 26 | TODO |
| jsonFormatter.ts | 261 | TODO |
| jsonRpcProtocol.ts | 284 | TODO |
| jsonSchema.ts | 330 | TODO |
| jsonc.ts | 64 | TODO |
| keyCodes.ts | 838 | TODO |
| keybindingLabels.ts | 184 | TODO |
| keybindingParser.ts | 102 | TODO |
| keybindings.ts | 290 | TODO |
| labels.ts | 484 | TODO |
| layout.ts | 166 | TODO |
| lazy.ts | 57 | DONE |
| lifecycle.ts | 974 | TODO |
| linkedList.ts | 151 | TODO |
| linkedText.ts | 55 | TODO |
| managedSettings.ts | 82 | TODO |
| map.ts | 1027 | TODO |
| markdownLinks.ts | 200 | TODO |
| marshalling.ts | 84 | TODO |
| marshallingIds.ts | 33 | TODO |
| media.ts | 22 | TODO |
| mime.ts | 146 | TODO |
| naturalLanguage/korean.ts | 423 | TODO |
| navigator.ts | 50 | TODO |
| network.ts | 483 | TODO |
| normalization.ts | 63 | TODO |
| numbers.ts | 121 | DONE |
| oauth.ts | 1423 | TODO |
| objects.ts | 298 | DONE |
| observable.ts | 8 | TODO |
| observableInternal/base.ts | 210 | TODO |
| observableInternal/changeTracker.ts | 98 | TODO |
| observableInternal/commonFacade/cancellation.ts | 7 | TODO |
| observableInternal/commonFacade/deps.ts | 10 | TODO |
| observableInternal/debugLocation.ts | 86 | TODO |
| observableInternal/debugName.ts | 148 | TODO |
| observableInternal/experimental/reducer.ts | 88 | TODO |
| observableInternal/experimental/time.ts | 118 | TODO |
| observableInternal/experimental/utils.ts | 60 | TODO |
| observableInternal/index.ts | 62 | TODO |
| observableInternal/logging/consoleObservableLogger.ts | 392 | TODO |
| observableInternal/logging/debugGetDependencyGraph.ts | 159 | TODO |
| observableInternal/logging/debugger/debuggerRpc.ts | 79 | TODO |
| observableInternal/logging/debugger/devToolsLogger.ts | 483 | TODO |
| observableInternal/logging/debugger/rpc.ts | 110 | TODO |
| observableInternal/logging/debugger/utils.ts | 67 | TODO |
| observableInternal/logging/logging.ts | 131 | TODO |
| observableInternal/map.ts | 79 | TODO |
| observableInternal/observables/baseObservable.ts | 193 | TODO |
| observableInternal/observables/constObservable.ts | 42 | TODO |
| observableInternal/observables/derived.ts | 194 | TODO |
| observableInternal/observables/derivedImpl.ts | 459 | TODO |
| observableInternal/observables/lazyObservableValue.ts | 152 | TODO |
| observableInternal/observables/observableFromEvent.ts | 182 | TODO |
| observableInternal/observables/observableSignal.ts | 65 | TODO |
| observableInternal/observables/observableSignalFromEvent.ts | 60 | TODO |
| observableInternal/observables/observableValue.ts | 129 | TODO |
| observableInternal/observables/observableValueOpts.ts | 35 | TODO |
| observableInternal/reactions/autorun.ts | 296 | TODO |
| observableInternal/reactions/autorunImpl.ts | 282 | TODO |
| observableInternal/set.ts | 76 | TODO |
| observableInternal/transaction.ts | 113 | TODO |
| observableInternal/utils/promise.ts | 171 | TODO |
| observableInternal/utils/runOnChange.ts | 63 | TODO |
| observableInternal/utils/utils.ts | 356 | TODO |
| observableInternal/utils/utilsCancellation.ts | 104 | TODO |
| observableInternal/utils/valueWithChangeEvent.ts | 29 | TODO |
| paging.ts | 392 | TODO |
| parsers.ts | 78 | TODO |
| path.ts | 1589 | TODO |
| performance.ts | 149 | TODO |
| platform.ts | 291 | TODO |
| policy.ts | 161 | TODO |
| ports.ts | 13 | TODO |
| prefixTree.ts | 259 | TODO |
| process.ts | 76 | TODO |
| processes.ts | 171 | TODO |
| product.ts | 504 | TODO |
| qrCode.ts | 477 | TODO |
| range.ts | 60 | DONE |
| resourceTree.ts | 187 | TODO |
| resources.ts | 458 | TODO |
| scrollable.ts | 522 | TODO |
| search.ts | 48 | TODO |
| sequence.ts | 34 | TODO |
| severity.ts | 56 | DONE |
| sseParser.ts | 246 | TODO |
| stopwatch.ts | 41 | DONE |
| stream.ts | 790 | TODO |
| strings.ts | 1465 | TODO |
| symbols.ts | 9 | DONE |
| ternarySearchTree.ts | 796 | TODO |
| tfIdf.ts | 240 | TODO |
| themables.ts | 117 | TODO |
| types.ts | 410 | DONE |
| uint.ts | 59 | DONE |
| uri.ts | 772 | TODO |
| uriIpc.ts | 163 | TODO |
| uriTemplate.ts | 291 | TODO |
| uriTransformer.ts | 51 | TODO |
| uuid.ts | 70 | DONE |
| validation.ts | 396 | TODO |
| verifier.ts | 88 | TODO |
| worker/webWorker.ts | 528 | TODO |
| worker/webWorkerBootstrap.ts | 44 | TODO |
| yaml.ts | 1701 | TODO |
| zip.ts | 91 | TODO |

## Dependency order used for batch 1

```
errors  <- assert  <- types
       \             /
        numbers   objects
```

## Suggested port order (next batches)

1. Small leaf utilities (no event/observable dependency): `arraysFind`, `equals`, `iterable`, `iterator`, `lazy`, `severity`, `stopwatch`, `symbols`, `sequence`, `range`, `hierarchicalKind`, `controlFlow`, `idGenerator`.
2. Collections & data structures: `collections`, `linkedList`, `linkedText`, `map`, `cache`, `paging`, `prefixTree`, `ternarySearchTree`, `resourceTree`, `arrays`, `comparers`.
3. Strings, paths & URIs: `strings`, `path`, `extpath`, `uri`, `uriIpc`, `uriTemplate`, `uriTransformer`, `glob`, `filters`, `mime`, `labels`, `keybindingLabels`, `keyCodes`, `keybindings`.
4. Buffers, hashes & encoding: `buffer`, `hash`, `marshalling`, `marshallingIds`, `json`, `jsonc`, `jsonEdit`, `jsonFormatter`, `jsonSchema`, `yaml`, `zip`, `normalization`.
5. Async / lifecycle / events: `async`, `cancellation`, `lifecycle`, `event`, `decorators`, `decorators/cancelPreviousCalls`, then the `observableInternal/**` tree.
6. Diff & text: `diff/diffChange`, `diff/diff`, `fuzzyScorer`, `tfIdf`, `search`, `stream`, `sseParser`, `parsers`.
7. Platform/host integration (needs host abstractions): `platform`, `process`, `processes`, `network`, `envfile`, `product`, `policy`, `verifier`, `oauth`, `actions`, `console`, `performance`, `date`, `color`, `themable`, `iconLabels`, `codicons*`, `htmlContent`, `image`, `qrCode`, `layout`, `scrollable`, `worker/**`, `naturalLanguage/korean`.
