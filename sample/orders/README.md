# Nest Orders Demo

API Rust dùng Nest Core và Hyper để gọi inventory worker qua transport được chọn trong cấu hình. Worker lưu tồn kho và idempotency bằng SQLite, PostgreSQL hoặc MySQL. Trên PostgreSQL và MySQL, tiến trình outbox chuyển sự kiện đã commit đến HTTP receiver qua crate `nest-outbox`. WebSocket và Socket.IO cung cấp luồng thông báo trực tiếp khi API xác nhận đơn mới.

## Chạy kiểm chứng

Dùng Rust 1.90, Node.js, npm, CMake và Docker. CMake dùng để biên dịch librdkafka. Trên Windows, dự án đóng gói protoc cho build gRPC. Trên các hệ điều hành khác, cài protoc hoặc khai báo đường dẫn qua biến PROTOC.

Chạy tại root của workspace.

```powershell
$localCmake = 'target/kafka-build-tools/cmake-3.31.6-windows-x86_64/bin/cmake.exe'
if (Test-Path $localCmake) { $env:CMAKE = (Resolve-Path $localCmake).Path }
cargo +1.90.0 build --locked -p nest-orders-demo -p nestrs-nest-outbox
cargo +1.90.0 test --locked -p nest-orders-demo
cd sample/orders
npm ci --ignore-scripts
npm run verify
```

Runner chạy TCP với WebSocket, TCP với HTTPS và Socket.IO, Redis, NATS, MQTT, RabbitMQ, Kafka, gRPC, PostgreSQL 17 và MySQL 8.4. Các broker và máy chủ cơ sở dữ liệu chạy trong container tạm với cổng loopback. Runner ghi báo cáo, log và tệp SQLite dưới `target/orders-verification/`.

Để chạy lại vài kịch bản, truyền tên sau `--`.

```powershell
npm run verify -- tcp-raw tcp-socketio
npm run verify -- redis nats mqtt rmq kafka grpc
npm run verify -- postgres mysql
```

Có thể đặt `ORDERS_BINARY` để runner dùng binary ở vị trí khác. Đặt thêm `OUTBOX_BINARY` đến binary `nest-outbox` để kiểm tra CLI độc lập trên cả hai backend.

## Gọi API

Chạy hai lệnh sau ở hai cửa sổ terminal từ root của workspace. Mặc định API lắng nghe `127.0.0.1:8080` và inventory worker dùng TCP tại `127.0.0.1:4300`.

```powershell
cargo +1.90.0 run --locked -p nest-orders-demo -- inventory
cargo +1.90.0 run --locked -p nest-orders-demo -- api
```

- `GET /api/inventory/health` kiểm tra tiến trình API.
- `GET /api/inventory/stock/DESK` đọc tồn kho từ worker.
- `POST /api/inventory/orders` nhận `order_id`, `sku` và `quantity`. Gửi lại cùng mã và dữ liệu trả về đơn đã lưu. Dùng lại mã với dữ liệu khác trả HTTP 409.
- `GET /api/openapi.json` trả tài liệu OpenAPI từ các route đã đăng ký với Nest Core.
- `GET /api/auth/profile` xuất hiện khi cấu hình `ORDERS_JWT_SECRET`. Gửi JWT HS256 có claim `sub` và `exp` qua header `Authorization: Bearer <token>`.
- Kết nối WebSocket ở `/ws` và gửi `{"event":"watch","data":"DESK"}` để nhận `order.created`. Với Socket.IO, dùng sự kiện `watch` và đọc ACK.

Đặt cùng giá trị `ORDERS_TRANSPORT` và `ORDERS_ENDPOINT` ở cả hai tiến trình khi dùng transport khác. `ORDERS_DB` chọn tệp SQLite cho worker. `ORDERS_HTTP_PORT` chọn cổng API. `ORDERS_WEBSOCKET=socketio` bật Socket.IO. Để thử HTTPS, tạo chứng chỉ thử nghiệm bằng `nest-orders-demo cert <thư-mục>` rồi đặt `ORDERS_TLS_DIRECTORY` tới thư mục đó. Runner dùng chứng chỉ này để xác thực kết nối TLS.

Với Kafka, chạy `nest-orders-demo prepare-kafka <địa-chỉ-broker>` để chuẩn bị hai topic cho request và reply. Runner tự thực hiện bước này qua Kafka Admin API.

## Migration và outbox

Đặt `ORDERS_DATABASE_URL` cho worker với URL `postgres://` hoặc `mysql://`. Worker dùng Store Kit để chạy migration và chia sẻ pool SQLx với SeaORM. Một giao dịch ghi tồn kho, bản ghi giữ hàng và sự kiện `order.created`.

CLI dùng `DATABASE_URL`, `ORDERS_DATABASE_URL` hoặc `--url` để kiểm tra và chạy migration. Lệnh `sql` xuất SQL offline. `--schema` chọn schema PostgreSQL hoặc tiền tố bảng MySQL.

```powershell
cargo +1.90.0 run --locked -p nest-orders-demo -- migrations status
cargo +1.90.0 run --locked -p nest-orders-demo -- migrations migrate
cargo +1.90.0 run --locked -p nest-orders-demo -- migrations sql --dialect mysql --from 0 --to 1 --statement-breakpoints
```

PostgreSQL áp dụng migration trong một giao dịch. MySQL yêu cầu MySQL 8.0.19 trở lên, strict SQL mode và một database đã tạo. Migration MySQL ghi tiến độ từng lệnh DDL để tiếp tục từ chỗ dừng.

Chạy thêm `nest-orders-demo outbox` với cùng URL cơ sở dữ liệu và `ORDERS_OUTBOX_RECEIVER` trỏ đến một HTTP receiver. Relay đánh dấu sự kiện đã gửi sau phản hồi HTTP 2xx. Receiver có thể nhận lại cùng sự kiện nếu mất phản hồi hoặc relay dừng trước khi đánh dấu và cần dùng header `Idempotency-Key` để nhận diện lượt gửi lại.

Relay lấy client HTTP có tên `outbox` từ DI của Core. Mỗi lần chuyển giao gửi một HTTP request. Relay giữ quyền điều phối lịch thử gửi lại.

ConfigModule đọc biến môi trường và tệp `.env`. Đặt `ORDERS_ENV_FILE` để chọn tệp khác. `ORDERS_JWT_SECRET` cần ít nhất 32 byte để bật route hồ sơ.
