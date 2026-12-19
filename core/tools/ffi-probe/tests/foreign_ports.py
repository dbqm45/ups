"""Implements the probe's foreign traits in Python, as the Swift adapters will, and drives them
through the core-side adapters over the C ABI. Run via scripts/check-ffi-probe.sh."""
import asyncio
import gc
import sys
import weakref

import ffi_probe as p


class DictStore(p.BlobStorePort):
    def __init__(self):
        self.blobs = {}
        self.protection = {}

    def read(self, path):
        return self.blobs.get(path)

    def write_atomic(self, path, data, protection):
        self.blobs[path] = data
        self.protection[path] = protection

    def list(self, prefix):
        return [k for k in self.blobs if k.startswith(prefix)]

    def delete(self, path):
        self.blobs.pop(path, None)


class FailingStore(DictStore):
    def write_atomic(self, path, data, protection):
        raise p.PortFailure.Storage("disk full")


class Http(p.HttpPortFfi):
    def __init__(self):
        self.requests = []

    async def send(self, request):
        self.requests.append(request)
        await asyncio.sleep(0)  # a real suspension point, as URLSession would have
        if "offline" in request.url:
            raise p.PortFailure.Network("no route")
        if "crash" in request.url:
            raise ValueError("unexpected bug in the adapter")
        return p.HttpResponseFfi(status=204, headers=[], body=b"")


class Session(p.TokenSessionPort):
    def __init__(self, log):
        self.log = log

    async def connect(self):
        await asyncio.sleep(0)
        self.log.append("connect")

    async def exchange(self, request):
        self.log.append("exchange")
        return bytes(reversed(request))


class Provider(p.TokenProviderPort):
    def __init__(self):
        self.log = []
        self.sessions = []

    def open_session(self):
        self.log.append("open")
        s = Session(self.log)
        self.sessions.append(weakref.ref(s))
        return s


def check(cond, what):
    if not cond:
        sys.exit(f"FAILED: {what}")
    print(f"ok: {what}")


def expect_error(fn, cls, what):
    try:
        fn()
    except cls as e:
        print(f"ok: {what} ({type(e).__name__}: {e})")
        return
    sys.exit(f"FAILED: {what}: no {cls.__name__}")


store = DictStore()
check(p.blob_roundtrip(store, "vault/rec-1", b"cipher") == b"cipher", "sync port: blob round trip")
check(store.protection["vault/rec-1"] == p.Protection.COMPLETE, "sync port: protection class passed")
check(store.blobs == {}, "sync port: delete reached the platform")
expect_error(lambda: p.blob_roundtrip(FailingStore(), "a", b"x"), p.PortFailure.Storage,
             "sync port: platform error mapped to the core and back")
expect_error(lambda: p.blob_roundtrip(store, "../escape", b"x"), p.PortFailure,
             "sync port: core rejects a path before calling the platform")


async def async_checks():
    http = Http()
    check(await p.http_status(http, "https://issuer.test/x") == 204, "async port: response status")
    check(http.requests[0].headers[0].name == "accept", "async port: request reached the platform")
    try:
        await p.http_status(http, "https://offline.test/")
        sys.exit("FAILED: network error not raised")
    except p.PortFailure.Network as e:
        print(f"ok: async port: network error ({e})")
    try:
        await p.http_status(http, "https://crash.test/")
        sys.exit("FAILED: unexpected exception not mapped")
    except p.PortFailure.Internal as e:
        print(f"ok: async port: unexpected exception becomes Internal ({e})")

    provider = Provider()
    answer = await p.token_exchange(provider, b"\x01\x02\x03", 3)
    check(answer == b"\x03\x02\x01", "session: exchange result")
    check(provider.log == ["open", "connect", "exchange", "exchange", "exchange"],
          "session: one session for all calls of the operation")
    # Results are concurrent-safe too: several operations in flight at once.
    results = await asyncio.gather(*(p.http_status(http, f"https://issuer.test/{i}") for i in range(8)))
    check(results == [204] * 8, "async port: concurrent calls")
    return provider


provider = asyncio.run(async_checks())
gc.collect()
check(all(ref() is None for ref in provider.sessions),
      "session: the core released the foreign session object (NFC sheet would close)")
print("all foreign-port checks passed")
