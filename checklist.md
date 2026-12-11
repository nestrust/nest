# Checklist — Core & Macros / source bàn giao sạch

## Kết quả kiểm tra tại workspace

Đã chạy 701 test debug trên Windows bằng Rust 1.90.0. Lượt trước đó qua 583 unit test release, 5 doctest và kiểm tra đóng gói hai crate. C4 theo dõi [207 file Core](reports/c4-file-review.csv) và [các hàm trong từng file](reports/c4-function-review.csv). Mỗi hàm dùng chung một kết luận cho các overload. Đối chiếu hành vi qua test tương ứng của upstream và bản Rust. Xem [cách kiểm chứng bản port](reports/implementation-report.md#how-the-port-is-checked).

Baseline: NestJS upstream 12.6.3. **10/11 mục implementation đã đóng theo checklist hiện có; 11/11 gap cụ thể CP46 đã xử lý ở mức source; đã sửa phần scoped HTTP filter còn ghi nhận trong C4.** C4 chưa đóng do đối chiếu toàn bộ declaration/case chưa đủ bằng chứng. Không build, test, Clippy. Không tự thêm task.

- Source: 354 file Rust; 69 file Rust cũ thay đổi và 4 file Rust mới so với CP47 ZIP.
- Giữ nguyên 122/122 file test Rust cũ và toàn bộ manifest.
- [Báo cáo](reports/implementation-report.md) · [Đối chiếu file](reports/c4-file-review.csv) · [Đối chiếu hàm](reports/c4-function-review.csv) · [Mapping test](reports/test-case-mapping.csv).

## 1. Phạm vi và nguyên tắc thực hiện (cố định)

| Dữ liệu gốc | Baseline |
|---|---|
| Upstream | `nest-12.6.3.zip` do người dùng cung cấp |
| SHA-256 upstream | `36eae56fbf032b5a26813fd7eda7e97be748cb8bbd51158052c5b5ac47a90dd3` |
| SHA-256 CP46 | `1e474c954f48f7447d9fec8d47aaa24f94cdeeab71cd07cb6453f5aef027fd77` |
| Core upstream | 320 file TS: 207 implementation, 111 test, 2 test utility |
| Mapping đường dẫn | 207/207 file implementation có counterpart Rust; không đồng nghĩa tương đương chức năng |
| Inventory khai báo | 1.538 dòng AST gồm 1.165 khai báo callable có thân, 128 chữ ký không có thân và 245 khai báo class/interface/type/enum |
| Macro | 19 anchor decorator đã chốt tại CP46 |
| Nhóm chức năng | 17 nhóm: CORE-01–16 và MACRO-01 |
| Gate lịch sử | 3/17 nhóm từng đạt CODE COMPLETE ở CP34 (DI, ApplicationConfig, REPL); không phải kết quả nghiệm thu CP46 |
| Rust | 1.90.0, edition 2024 |

- Dùng upstream ZIP làm nguồn chuẩn duy nhất cho Core; mở trực tiếp source, các test tương ứng và Rust counterpart. Không lấy phiên bản NestJS khác làm chuẩn.
- Port **hành vi và contract**, không dịch từng dòng TypeScript, không bắt buộc giữ tên helper JS nếu Rust đã có hành vi tương đương. Giữ cấu trúc source, API hiện có và kiến trúc native Rust đã thống nhất.
- Không mở rộng sang Common, Platform, Microservices, WebSockets hay package khác; chỉ hoàn thiện interface và integration thuộc trách nhiệm Core, kể cả khi cần fake adapter/test double để kiểm chứng contract. Không đưa fake adapter vào đường chạy production như implementation thật.
- Giữ nguyên dependencies/Cargo manifests, test hiện có và source cũ trừ những đoạn cần sửa. Chỉ thêm test Rust native khi thiếu coverage cho hành vi upstream hoặc phần sửa mới. Nếu một contract thật sự cần dependency chưa có, ghi rõ blocker và phương án; không dùng stub hoặc tự viết lại cả thư viện để che blocker.
- Tập trung viết source trước, không dừng vì thiếu mạng/crate. Không chạy build, test, Clippy giữa các khối implementation. Không tạo thêm ZIP/checkpoint trung gian.
- Không mở task mới cho cải tiến riêng Rust (tối ưu cực đoan, concurrency hardening, kiểu generic tùy ý, hot reload...) nếu không cần cho contract upstream đã chốt. Nếu phát hiện thiếu sót thực sự của upstream, sửa ngay trong khối sở hữu tương ứng; không tách thêm đợt.
- Rollback chỉ bao phủ trạng thái Core sở hữu theo contract; không hứa rollback mọi side effect của code người dùng. Không phá hành vi all-settled của `addDynamicModules()` để áp dụng atomicity một cách máy móc.

## 2. Kế hoạch: một đợt implementation + một đợt kiểm thử

| Khối | Nội dung | Nhóm chịu trách nhiệm | Điều kiện kết thúc |
|---|---|---|---|
| A | Application, Lifecycle, Adapter, Router, Pipeline, Security | CORE-04–10, CORE-14 | Sửa đủ 11 thiếu sót đã biết và các khác biệt upstream trực tiếp liên quan |
| B | Đối chiếu toàn bộ Core còn lại; rà soát contract chung | CORE-01–03, CORE-11–13, CORE-15–16 | Không còn hành vi upstream chưa phân loại/thiếu implementation trong phạm vi |
| C | Macros + đối chiếu chéo, đóng gói toàn bộ implementation | MACRO-01 và kiểm tra liên nhóm A/B | 19 anchor có mapping hành vi; đủ bằng chứng đóng source gate, hoặc ghi blocker thật |
| D | Local regression (sau khi source xong) | Toàn bộ workspace | Build, test, Clippy thực tế PASS; không còn lỗi/regression thuộc phạm vi |

**A, B, C là ba khối công việc trong cùng một đợt implementation, không phải ba checkpoint.** Làm liên tục đến khi hết phạm vi hoặc gặp blocker thật sự; chỉ bàn giao một ZIP full source cuối đợt. D để người dùng chạy local theo yêu cầu đã thống nhất.

## 3. Checklist implementation

**Evidence hiện tại:** [báo cáo bàn giao](reports/implementation-report.md), [11 gap cố định](reports/cp47-gap-review.csv), [source thay đổi](reports/source-changes.csv), [đối chiếu 320 upstream files](reports/c4-file-inventory.csv). A1–A4, B1–B3, C1–C3 đã đóng ở mức source theo các contract được xử lý; phần lỗi cụ thể scoped HTTP filter/origin trong C4 đã sửa. Đã bàn giao ZIP sạch. Gate tổng C4 chưa đủ bằng chứng semantic audit; D tạm hoãn.

### [ ] A — Hoàn thiện Application, Lifecycle, Adapter, Routing và Security

**Các file/thư mục cần đọc cùng nhau:** `nest-application`, `nest-application-context`, `nest-factory`, `application-config`, `adapters/`, `hooks/`, `router/`, `middleware/`, `guards/`, `pipes/`, `interceptors/`, `exceptions/`, `errors/`, `security/`, các interface tương ứng.

Hoàn tất toàn bộ 11 thiếu sót cụ thể từ báo cáo CP46:

- [x] **A1 — Application integration & lifecycle (gap 01, 02, 03, 06) — SOURCE COMPLETE.** `connectMicroservice`: inherited config dùng cùng instance khi bật, config độc lập khi tắt; `deferInitialization`, listener registration, cờ lifecycle và start/close đúng thứ tự. `useWebSocketAdapter`/`registerWsModule`: lưu adapter, đăng ký trước lifecycle, từ chối client khi chưa ready, mở nhận client khi init hoàn tất, cảnh báo khi đổi adapter quá muộn, cleanup. Instrumentation cho `use()` và global filters/guards/pipes/interceptors đăng ký trực tiếp, giữ fallback an toàn. Shutdown hook: đăng ký signal thực sự trong runtime, tự kích hoạt close mà không bắt caller poll thủ công, xử lý trùng signal và cleanup; tách chính sách process exit phù hợp Rust/OS.
- [x] **A2 — HTTP adapter & transport contract (gap 04, 05) — SOURCE COMPLETE (Core/platform boundary).** Adapter bên ngoài có thể sở hữu server, đăng ký route/middleware và nhận hook/callback theo hợp đồng Core; init, listen, bind error, underlying server, URL/protocol, close đúng lifecycle. Có contract nhận TCP/IPC (Unix socket trên hệ hỗ trợ) và HTTPS/config/server tùy adapter; hỗ trợ native trong phạm vi transport/dependencies hiện có, không bắt buộc tự triển khai TLS hay cả Express/Fastify. Nếu transport cụ thể chưa hỗ trợ, không báo thành công giả; ghi rõ giới hạn và phân biệt phần Core với phần Platform. Rà soát các HTTP verb, normalizePath, parser, CORS, request/response hooks, not-found/error handler.
- [x] **A3 — Router, middleware, enhancer pipeline (gap 07, 08) — SOURCE COMPLETE (native contract).** Host string/array và host regex hoặc native contract có khả năng biểu đạt hành vi tương đương; capture và non-match fallback theo upstream. Dùng chung matcher/path composition cho router, exclusion và middleware; giữ đúng thứ tự global prefix, URI/header/media/custom versioning, path arrays, optional/wildcard/escape, conflict precedence và HTTP method. Pipeline giữ thứ tự guards → interceptors bao quanh pipes/handler → response/exception. Hỗ trợ multi-value stream/deferred result, last-value response, SSE streaming, completion/error/cancel/backpressure theo upstream contract; giữ API single-response Future tương thích. Không tự xây toàn bộ RxJS. Rà soát exceptions, request-scoped enhancers, redirects, status/header và response passthrough; giữ behavior middleware `next`, mount/exclude và error propagation.
- [x] **A4 — Security (gap 09, 10, 11) — SOURCE COMPLETE.** `enableCsrfProtection` và `useSecurityHeaders` mỗi loại chỉ đăng ký một lần trước init/listen; adapter thiếu capability trả lỗi đúng. Một security hook đặt tại vị trí đăng ký feature đầu tiên trong middleware chain; headers luôn chạy trước CSRF bất kể thứ tự bật feature. Resolve exclusion tại init từ global prefix/versioning cuối cùng. Kiểm tra response kết thúc sớm trước hook, remove headers (bao gồm X-Powered-By nếu adapter có), safe/unsafe methods, origin/forwarded host, rejection và config validation theo `security/` upstream; không thay bằng security policy ngoài scope.

**Nghiệm thu source hiện tại — cùng 11 gap đã chốt, không thêm task:**

| Gap | Trạng thái implementation | Evidence chính |
|---|---|---|
| 01 | [x] Native equivalent | Hybrid transport lifecycle/config context, independent/inherited config |
| 02 | [x] Native equivalent | `register_ws_inner`, `accept_ws_clients`, `close_ws`; `websocket_registration_readiness_and_close` |
| 03 | [x] Native equivalent | Direct enhancer identity/ordering, instrumentation |
| 04 | [x] Platform boundary | Adapter contract, wire hooks, deferred body lifetime |
| 05 | [x] Platform boundary | `ServerControl.listenTarget`, `UnixSocketPath`, `getUrl`, `native_ipc_serves_http_and_removes_owned_socket` |
| 06 | [x] Native equivalent | Signal registration/dedup, shared shutdown outcome |
| 07 | [x] Native equivalent | `HostMatcher`, `matchHost`, `resolveRouteFrom`, `host_matcher_and_const_metadata_and_last_value` |
| 08 | [x] Native equivalent | `NativeResultStream`, `ExternalContextCreator.resolveResult`, `GuardsConsumer.fromStream`, `prepareSseBody`, `prepareResultStream`, `sseValueWithLimitTyped` |
| 09 | [x] Source complete | Duplicate/late/capability validation trước đăng ký |
| 10 | [x] Source complete | Exact CSRF exclusion, prefix/version tại init, adapter matching options |
| 11 | [x] Source complete | Một ordered security hook, headers trước rejection, parser/router boundary |

A4 đã được đánh dấu ở mức **implementation các gap 09–11**, không có nghĩa là toàn bộ CORE-14 và mọi upstream test đã được nghiệm thu. Đối chiếu trực tiếp `security/cross-origin-protection.ts`, `security/http-security-hook.ts`, `security/security-headers.ts`, các phần liên quan trong `nest-application.ts`, `router/utils/exclude-route.util.ts` và test upstream: Rust giữ `CsrfProtectionOptions` typed, HTTP(S) origin parser bảo thủ và hành vi normalize trusted origin đã có test native; không giả lập JS non-boolean/Promise predicate vì chữ ký Rust chỉ trả `bool`. Thực thi matcher exact không dùng regex dependency mới, không đổi matcher router mặc định. `HttpRequest::new` giữ convenience canonicalization, wire/custom adapter giữ method gốc. Những khác biệt này được ghi rõ, không tuyên bố tương đương mọi input JavaScript.

Evidence test source mới: `unit_tests/security/upstream_exclusion_contracts.rs` (4 case), `tests/security_migration_order.rs` (1 case). Test cũ giữ nguyên. Tất cả chưa chạy. Xem `reports/cp47-gap-review.csv` để truy từng gap; **11/11 gap cụ thể đã đóng source**. Gate tổng A còn mở vì inventory toàn nhóm chưa nghiệm thu hết.

**Gate A:** 11/11 gap được xử lý hoặc có phân loại native equivalent/platform boundary với bằng chứng cụ thể; các contract khác trong 8 nhóm của A đã review theo inventory, có test case mapping. Không còn placeholder cho hành vi thực sự thuộc Core.

### [ ] B — Đóng các nhóm Core còn lại bằng source upstream

Không viết lại các module đã đúng. Rà soát theo cụm source cùng trách nhiệm, sửa tất cả thiếu sót liên quan trong cùng lượt.

- [x] **B1 — DI & module graph + scanner + app config (CORE-01, 02, 03) — SOURCE COMPLETE (native integration gate).** Giữ các phần DI 23/23 gate lịch sử; chỉ kiểm tra lại đường tích hợp CP46 và các contract bị ảnh hưởng. Đối chiếu module compiler/token, provider/alias/factory/value/class, import/export/global/dynamic modules, forward refs, circular graph, request/transient scopes, context/inquirer, lazy module, override/preview, scanner và metadata inheritance, enhancer registration, config propagation. Kiểm tra metadata index/ownership và lỗi bootstrap/lazy-load không để Core ở trạng thái sai. Không mở rộng transaction thành hệ thống rollback side effect tổng quát.
- [x] **B2 — Discovery, Reflector, Helpers, Graph Inspector, REPL (CORE-11, 12, 13, 15) — SOURCE COMPLETE (native implementation).** Đối chiếu public API, metadata inheritance/merge/override, discovery filters và scope, execution context/argument extraction, context id, logger/package loading equivalents, serialized graph và partial graph/error snapshot, enhancer/node/edge identity; REPL native command, discovery, error handling. JS reflection/proxy/dynamic require không cần tồn tại nguyên dạng nếu contract đã được đáp ứng.
- [x] **B3 — Contracts/exports và liên kết (CORE-16) — SOURCE COMPLETE (public native contract).** Rà soát `index.rs`, interfaces, re-export, constants/tokens và public signatures dùng chung Core/Macros. Đảm bảo không thiếu API mà user code hoặc adapter cần để sử dụng các tính năng upstream đã migrate; kiểm tra compatibility của examples và integration tests hiện có. Không tạo public stub để làm đẹp mapping. Kiểm tra các contract chéo A/B, sửa ngay nếu lỗi.

**Gate B:** toàn bộ 207 đường dẫn implementation đã được xét theo hành vi; nhóm từng code complete không cần phát triển lại nếu contract không đổi. 1.538 dòng inventory có disposition rõ ràng theo cụm chức năng; không dùng `NAME_CANDIDATE`/`NO_NAME_CANDIDATE` như kết luận parity.

### [ ] C — Hoàn thiện Macros và chốt toàn bộ source

- [x] **C1 — Metadata & DI decorators — SOURCE COMPLETE (native contract):** Module, Global, Injectable, Controller, Inject, Optional, SetMetadata. Kiểm tra macro expansion khớp descriptor/metadata của runtime scanner, injector, reflector; imports/providers/exports, token/optional/injection field, generic registration và conditional compilation trong phạm vi API native đã cam kết.
- [x] **C2 — Enhancer và routing decorators — SOURCE COMPLETE (native implementation):** UseGuards, UsePipes, UseInterceptors, UseFilters, Version, request-mapping (Get/Post/…); thứ tự, scope, metadata inheritance, compile-time validation; typed enhancer/instance expressions, generic impl và trait UFCS ở các trường hợp cần thiết cho contract.
- [x] **C3 — HTTP parameter & response decorators — SOURCE COMPLETE (native contract):** route-params, create-route-param-metadata, HttpCode, Header, Redirect, Sse. Argument extraction, custom factory/data, pipes, response behavior, stream contract; thêm diagnostic đúng cho input không hợp lệ. Rà soát `Catch` và các native alias liên quan Core hiện có nhưng không tự mở rộng số anchor upstream. Tổng cộng C1–C3 bao phủ đúng 19 anchor trong CP46.
- [ ] **C4 — Audit và đóng gói một lần (đã bàn giao ZIP sạch; chưa đóng semantic gate):** đối chiếu liên nhóm, cập nhật evidence theo mục 4, bổ sung test code cho case upstream chưa được cover, giữ test cũ. So sánh file/dependency/test inventory với CP46, kiểm tra ZIP CRC và danh sách file; bàn giao ZIP full source cùng checklist này và báo cáo delta. Không tạo CP trung gian cho từng khối.

**Gate C:** 19/19 macro anchor có evidence và tất cả 17 nhóm đạt CODE COMPLETE theo định nghĩa mục 4. Nếu còn blocker implementation, báo chính xác mục nào, upstream contract nào, lý do nào; không gắn nhãn 100% giả. Source complete không có nghĩa runtime đã được kiểm chứng.

## 4. Quy tắc nghiệm thu — không sinh checklist vô hạn

Dùng dữ liệu sẵn có trong `reports/` thay vì tạo hàng nghìn task mới:

| File baseline | Dùng để |
|---|---|
| `UPSTREAM-BASELINE.md` | Nguồn chuẩn, ranh giới port |
| `cp46-upstream-file-comparison.csv` | Kiểm soát toàn bộ 207 file implementation |
| `cp46-upstream-declaration-comparison.csv` | Định vị 1.538 khai báo; không suy luận parity từ tên |
| `cp46-upstream-macro-comparison.csv` | Đối chiếu đúng 19 anchor |
| `test-case-mapping.csv`, `reviewed-test-links.csv` | Đối chiếu assertion và case Rust ↔ upstream |
| `MASTER-CHECKLIST.md`, `implementation-report.md` | Lịch sử và delta, không tự động kế thừa trạng thái PASS |

**Disposition cho từng contract/declaration (có thể gom nhiều dòng cùng một evidence):**

- `IMPLEMENTED` — đã đọc code và hành vi tương ứng tồn tại; ghi đường dẫn/symbol Rust, case liên quan.
- `NATIVE_EQUIVALENT` — Rust thực hiện cùng observable behavior bằng API/thuật toán khác; mô tả ngắn cách thay thế.
- `NOT_APPLICABLE` — chỉ cho cơ chế JS riêng không có nghĩa vụ hành vi tương ứng, hoặc typed input không thể tồn tại; có lý do. Không dùng cho chức năng thật sự chưa làm.
- `OUTSIDE_CORE` — upstream giao cho Platform/WebSockets/Microservices; Core phải có phần integration đúng. Ghi boundary và evidence của integration, không bỏ qua contract Core.
- `MISSING`/`PARTIAL` — thiếu hành vi thật, sửa ngay trong A/B/C. `BLOCKED` chỉ khi có blocker cụ thể không thể xử lý với ràng buộc hiện tại.

**CODE COMPLETE (100% implementation trong scope cố định)** chỉ khi:

- 17/17 nhóm chức năng đã review, không còn `MISSING`, `PARTIAL`, `BLOCKED` hay `UNREVIEWED` cho contract bắt buộc thuộc scope.
- 207/207 file và toàn bộ inventory được đối chiếu theo cụm hành vi. Các dòng overload, kiểu dữ liệu và hàm nội bộ dùng chung bằng chứng của contract tương ứng. Tận dụng hồ sơ component và kết quả test phiên bản hiện tại trước khi mở lại một cụm đã rà. Macro có 19 anchor cần đối chiếu.
- Các test upstream được mapping theo hành vi/ assertion; test Rust theo chuẩn native, có thể gom nhiều upstream case vào một test. Không bắt chước cấu trúc `.spec.ts`. Giữ toàn bộ test hiện có, bổ sung phần thiếu.
- `test-case-summary.json` đã tái kiểm kê tĩnh: 2,184 static case rows, 1,468 unresolved case mappings, 635 Rust test declarations. Đây là inventory, không phải kết quả chạy test. Trường hợp parameterized/dynamic tests phải kiểm tra dữ liệu biến thể, không chỉ số dòng.
- Manifest dependencies không đổi, không có stub cho contract bắt buộc, không mở package ngoài scope; cung cấp evidence có thể truy về source thực tế.

**Bảng tiến độ chính:** báo số nhóm code complete / 17, số contract đã phân loại / tổng inventory, số gap thật còn mở, số macro anchor đã review / 19 và số case chưa mapping. Không tự ước lượng % implementation từ số dòng code/file/test. Chỉ công bố 100% khi đạt đủ gate ở trên. Khi chưa đạt, báo blocker/thiếu sót còn lại trong phạm vi cũ, không tự mở rộng phạm vi.

## 5. [ ] D — Regression một lượt trên máy local

Chỉ thực hiện sau khi A–C đạt source gate. Đây là giai đoạn **validation**, không phải thêm feature mới.

- [ ] Dùng toolchain Rust 1.90.0 và manifests hiện có. Resolve dependency/lockfile nếu chưa có (`cargo fetch`, không `cargo update` tùy tiện).
- [ ] Từ root workspace, chạy lần lượt (PowerShell hoặc terminal):

  ```sh
  cargo fetch
  cargo fmt --all -- --check
  cargo check --workspace --all-targets --all-features
  cargo build --workspace --all-targets --all-features
  cargo test --workspace --all-targets --all-features
  cargo test --workspace --doc --all-features
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  ```

  Nếu các feature không thể bật đồng thời theo manifest thì chạy các tổ hợp hợp lệ tương ứng. Giữ log từng lệnh, exit code và hash source. Format là kiểm tra riêng; không tự thay đổi code chỉ để sửa unrelated formatting.
- [ ] Chạy các macro compile-fail/compile-pass và integration/regression runner đã có trong `tools/upstream-audit/` theo hướng dẫn README của runner; kiểm tra coverage từng contract. Bao gồm mock adapter/hybrid, lifecycle signal, host/version/prefix, middleware/security ordering, stream/SSE cancellation, DI/lazy graph và macro conditional/generic cases.
- [ ] Sửa tất cả lỗi compile, behavior và regression thuộc phạm vi, chạy lại bộ kiểm thử trên source đã sửa; không thêm tính năng ngoài upstream.
- [ ] **CLOSED** chỉ khi mọi nhóm đạt CODE COMPLETE, log kiểm thử thực tế thành công, không còn case bắt buộc không được cover, các khác biệt native/outside-scope được giải trình. Đóng gói bản release cuối cùng.

## 6. Bàn giao

| Mốc | Artifact | Trạng thái ban đầu |
|---|---|---|
| Sau A–C | Một full-source ZIP (Core + Macros), `checklist.md`, báo cáo delta và mapping đã cập nhật | Đã bàn giao ZIP sạch; C4 chưa đủ evidence để đóng gate |
| Sau D | Full-source ZIP cuối cùng, log build/test/Clippy và kết quả regression | Tạm hoãn local |

Không chuyển sang package tiếp theo khi Core & Macros chưa đạt gate đã thống nhất. Không đổi số lượng nhóm chức năng chỉ vì phát hiện thêm một trường hợp biên; cập nhật evidence và sửa trong nhóm hiện có.

## C4 — Clean Source revision 2 (source-only)

- [x] External class filters: use initialized host/context instance, skip missing slots and preserve filter order; no DI construction on exception path.
- [x] External global filters: accept transport-specific `APP_FILTER` metadata, merge static + direct external + scoped on context entry, skip scoped in static context, do not invoke HTTP-only filters externally.
- [x] External execution boundary: catch synchronous/async callback unwind before selecting filters.
- [x] Reconcile historical case status: 6 `known_gap` and 10 `partial_behavior` rows reviewed, with native differences documented; 2 external case rows mapped.
- [ ] C4 full audit: 109/1,538 declaration source-reviewed, 1,429 not reviewed in C4; 1,576/2,184 case rows still unreviewed. The 19 macro anchors still require full contract review. These counts are not percentages of implementation.
- [ ] D remains deferred; no Cargo commands or test execution.

Source-review increment: +44 declarations, +18 case mappings, +8 Rust test declarations. Earlier clean-source summary reported 1,588 unresolved cases; recount of its CSV including both `known_gap` and `partial_behavior` gives 1,594. Current count is 1,576. No unresolved row was silently deleted. Native external filter factories require the transport to resolve the exact host in the same request context before binding; global APP_* uses the existing root-inquirer convention. `native_external_enhancers::filter` is a doc-hidden macro helper and now returns `Option<SelectedExternalFilter>`. The user-facing descriptor shape and dependencies remain unchanged.

## C4 — Clean Source revision 3 (source-only)

- [x] Discovery/Reflector: live wrapper descriptor metadata; actual class rather than stale DI type token; replacement carries its own metadata; provider/controller identity isolation; no foreign-reflector fallback.
- [x] Reflector: missing-value-aware optional transform, preserving explicit null and legacy value-only API.
- [x] Source-review Discovery, MetadataScanner, class-ref registry, ApplicationConfig and Reflector value API; update case mapping for these and execution-context/handler storage.
- [ ] C4 full audit: 197/1,538 declarations source-reviewed; 1,341 not reviewed in C4; 1,468/2,184 case rows unresolved. Generic transformed-decorator typed inference (Reflector rows 22 and 54 and case 76) remains unestablished.
- [ ] D remains deferred; no build, test or Clippy.

R3 adds 88 source-reviewed declarations and 108 reviewed case mappings with 11 new test declarations. All prior 128 test files preserved byte-for-byte. Metadata stored on exact live wrapper, not historical module declaration. The existing A/B/C1–C3 gates remain 10/11; no claim of full behavioral parity.

## C4 — Clean Source revision 4 (source-only)

- [x] Reflector typed generic transform and lookup; shared metadata key registry, compile-time constructor separation, typed merge and explicit missing/null semantics.
- [x] PathsExplorer optional slash and root path normalization; nested RouterModule mount normalization.
- [x] Review cookie signer/parser/serializer/request helpers, adapter cookie contract, adapter host events and PathsExplorer source; map corresponding upstream cases.
- [ ] C4 full audit: 230/1,538 declarations source-reviewed; 1,308 still not reviewed in C4. 1,382/2,184 case rows unresolved. The flat-route mixed bare-module ordering and the 19 final macro contracts remain pending; JSON-compatible typed metadata is a native adaptation, not exact TS conditional typing.
- [ ] D remains deferred; no build, test or Clippy.

R4 adds 33 declaration dispositions, 86 case dispositions and 12 test declarations. All 129 prior test files retained byte-for-byte. The original ten A/B/C1–C3 gates remain 10/11; C4 remains open.

## C4 — Clean Source revision 5 (source-only)

- [x] Mixed bare-module route flatten and application-local RouterModule registration.
- [x] Header callback expressions and stacked header decorator order.
- [x] Guard Future<Stream> native adapter and last-value short-circuit behavior.
- [x] Source review of route parameters, guards, pipes, RouterModule and loader/error helpers; 19 macro anchors assessed with separate native/partial statuses.
- [ ] C4 full audit: 250/1,538 declaration rows source-reviewed; 1,288 not reviewed; 1,317/2,184 case mappings unresolved. 10/19 macro anchors reviewed native, 9 partial. Source-only evidence, not runtime parity.
- [ ] D remains deferred; no Cargo build, tests or Clippy run.

R5 preserves all 423 prior paths and 109 previous test-bearing files. Adds 1 Rust file and 9 test declarations; modifies 8 Rust files. No dependency changes. Known remaining differences are documented in reports/c4-macro-inventory.csv; in particular SSE pending-character limit, external Controller enhancer binding, custom decorator callbacks, and strict duplicate module mounts.

## C4 — Clean Source revision 6 (source-only)

- [x] Add SSE push producer backlog accounting and route budget propagation; preserve bounded sender and native pull stream.
- [x] Add non-HTTP Controller method enhancer generation, explicit mixed-transport class options, scanner registration deduplication.
- [x] Add reusable native custom parameter decorator and registration-time enhancer callbacks.
- [x] Add explicit last-wins mount policy integrated into dynamic module registration; preserve strict legacy APIs.
- [ ] C4 full audit: 291/1,538 declaration rows source-reviewed, 1,247 not reviewed; 1,242/2,184 case rows unresolved (including partial). Macro 10/19 source-reviewed native; 9 partial. SSE immediate stalled-socket close and external custom parameter metadata remain unestablished; see current report.
- [ ] D remains deferred; no Cargo build/test/Clippy.

R6 adds 41 source declaration dispositions, 75 resolved case dispositions, 15 explicitly partial SSE cases and 14 test declarations (not run). Existing 10 implementation gates remain closed; C4 is not closed.

## C4 — Clean Source revision 7 (source-only)

- [x] Forward SSE fatal push overflow through the prepared body and Readable into the native HTTP/1 connection select loop, without waiting for the next body poll.
- [x] Generate external Custom parameter metadata with schema and DI/inline pipes; merge it into the host-context execution pipeline.
- [x] Share transport-neutral custom decorator enhancements between HTTP and external contexts; add regression source for the new contracts.
- [ ] C4 full audit: 304/1,538 declaration rows source-reviewed; 1,234 not reviewed; 1,212/2,184 case rows unresolved (including partial). Macro 10/19 reviewed native, 9 partial. Exact Node drain thresholds, platform-specific abort observation and remaining semantic audit not established.
- [ ] D remains deferred; no Cargo build/test/Clippy.

R7 adds 13 declaration dispositions and 31 new case mappings; net unresolved reduction 30 after canonical review-link reconciliation (random context-ID parity remains partial). Six new Rust test declarations, all 670 previous retained. All original 10 implementation gates remain closed; no new checklist group.

## C4 — Clean Source revision 8 (source-only)

- [x] Preserve explicit empty version arrays, stacked Version precedence and typed neutral/default versioning across router and middleware.
- [x] Reuse class and method Guard/Pipe/Interceptor metadata for dual-use HTTP and external handlers without duplicate graph references.
- [x] Review four additional macro metadata anchors and add regression source for versioning, exclusions and shared enhancer contracts.
- [ ] C4 full audit: 312/1,538 native declaration dispositions; 17 partial; 1209 not reviewed; 1,187/2,184 case rows unresolved. Macro metadata 14/19 native; 5 partial. See current report for remaining semantic differences.
- [ ] D remains deferred; no Cargo build/test/Clippy.

All original 10 implementation gates remain closed; C4 is not closed. Eight new test declarations, 676 previous preserved; no new dependencies or checklist group.
