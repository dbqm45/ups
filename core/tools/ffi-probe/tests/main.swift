// Implements the probe's foreign traits in Swift, as the iOS adapters will, and drives them
// through the core-side adapters over the C ABI. Run via scripts/check-ffi-probe.sh where a
// Swift toolchain is installed (CI on Linux).
import Foundation

final class Log: @unchecked Sendable {
    private let lock = NSLock()
    private var entries: [String] = []
    func add(_ entry: String) { lock.lock(); entries.append(entry); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return entries }
}

final class DictStore: BlobStorePort, @unchecked Sendable {
    private let lock = NSLock()
    private var blobs: [String: Data] = [:]
    var count: Int { lock.lock(); defer { lock.unlock() }; return blobs.count }
    func read(path: String) throws -> Data? { lock.lock(); defer { lock.unlock() }; return blobs[path] }
    func writeAtomic(path: String, data: Data, protection: Protection) throws {
        guard protection == .complete else { throw PortFailure.Storage(message: "wrong class") }
        lock.lock(); blobs[path] = data; lock.unlock()
    }
    func list(prefix: String) throws -> [String] {
        lock.lock(); defer { lock.unlock() }; return blobs.keys.filter { $0.hasPrefix(prefix) }
    }
    func delete(path: String) throws { lock.lock(); blobs[path] = nil; lock.unlock() }
}

final class Http: HttpPortFfi {
    func send(request: HttpRequestFfi) async throws -> HttpResponseFfi {
        await Task.yield()
        if request.url.contains("offline") { throw PortFailure.Network(message: "no route") }
        return HttpResponseFfi(status: 201, headers: [], body: Data())
    }
}

final class Session: TokenSessionPort {
    let log: Log
    let closed: Log
    init(log: Log, closed: Log) { self.log = log; self.closed = closed }
    deinit { closed.add("closed") }  // where the iOS adapter ends the NFCTagReaderSession
    func connect() async throws { await Task.yield(); log.add("connect") }
    func exchange(request: Data) async throws -> Data { log.add("exchange"); return Data(request.reversed()) }
}

final class Provider: TokenProviderPort {
    let log = Log()
    let closed = Log()
    func openSession() throws -> TokenSessionPort { log.add("open"); return Session(log: log, closed: closed) }
}

func check(_ condition: Bool, _ what: String) {
    if !condition { print("FAILED: \(what)"); exit(1) }
    print("ok: \(what)")
}

let store = DictStore()
check(try blobRoundtrip(store: store, path: "vault/rec-1", data: Data([1, 2])) == Data([1, 2]),
      "swift sync port: blob round trip")
check(store.count == 0, "swift sync port: delete reached the platform")

check(try await httpStatus(http: Http(), url: "https://issuer.test/") == 201, "swift async port: status")
do {
    _ = try await httpStatus(http: Http(), url: "https://offline.test/")
    check(false, "swift async port: network error raised")
} catch PortFailure.Network(let message) {
    check(message == "no route", "swift async port: network error mapped")
}

let provider = Provider()
check(try await tokenExchange(provider: provider, request: Data([1, 2, 3]), calls: 2) == Data([3, 2, 1]),
      "swift session: exchange result")
check(provider.log.all == ["open", "connect", "exchange", "exchange"], "swift session: one session")
check(provider.closed.all == ["closed"], "swift session: released by the core (deinit ran)")
print("all Swift foreign-port checks passed")
