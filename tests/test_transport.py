"""Offline tests for built-in provider transport; no requests to music services."""
import importlib.machinery
import importlib.util
from io import BytesIO
from pathlib import Path
import unittest
from unittest import mock
import urllib.request

path = Path(__file__).resolve().parents[1] / "lyrics_overlay.pyw"
loader = importlib.machinery.SourceFileLoader("overlay_transport", str(path))
spec = importlib.util.spec_from_loader(loader.name, loader)
lo = importlib.util.module_from_spec(spec)
loader.exec_module(lo)


class SyntheticResponse(BytesIO):
    def __init__(self, payload, headers=None):
        super().__init__(payload)
        self.headers = headers or {}
        self.read_sizes = []

    def read(self, size=-1):
        self.read_sizes.append(size)
        return super().read(size)


class TestTransport(unittest.TestCase):
    def run_request(self, payload, headers=None):
        response = SyntheticResponse(payload, headers)
        with mock.patch.object(lo.urllib.request, "build_opener") as build:
            build.return_value.open.return_value = response
            result = lo.http_json("https://example.invalid/test", data=b"synthetic", headers={"X-Test": "1"})
            self.assertIsInstance(build.call_args.args[0], lo._HTTPSOnlyRedirect)
            req = build.return_value.open.call_args.args[0]
            self.assertEqual(req.full_url, "https://example.invalid/test")
            self.assertEqual(req.data, b"synthetic")
            self.assertEqual(req.get_header("X-test"), "1")
            self.assertEqual(build.return_value.open.call_args.kwargs["timeout"], 8)
        return result, response

    def test_json_and_jsonp_keep_existing_valid_behavior(self):
        for body in (b'{"fixture":1}', b'callback({"fixture":1});', b'\xef\xbb\xbf {"fixture":1}'):
            with self.subTest(body=body):
                result, response = self.run_request(body)
                self.assertEqual(result, {"fixture": 1})
                self.assertEqual(response.read_sizes, [lo.MAX_PROVIDER_RESPONSE_BYTES + 1])
                self.assertTrue(response.closed)

    def test_exact_bound_accepted(self):
        with mock.patch.object(lo, "MAX_PROVIDER_RESPONSE_BYTES", 32):
            body = b'{"fixture":1}'.ljust(32, b" ")
            result, response = self.run_request(body, {"Content-Length": "32"})
            self.assertEqual(result, {"fixture": 1})
            self.assertEqual(response.read_sizes, [33])

    def test_declared_large_response_never_read(self):
        response = SyntheticResponse(b'{}', {"Content-Length": str(lo.MAX_PROVIDER_RESPONSE_BYTES + 1)})
        with mock.patch.object(lo.urllib.request, "build_opener") as build:
            build.return_value.open.return_value = response
            with self.assertRaisesRegex(ValueError, "size limit"):
                lo.http_json("https://example.invalid/test")
        self.assertEqual(response.read_sizes, [])
        self.assertTrue(response.closed)

    def test_missing_malformed_or_false_length_still_bounded(self):
        for headers in ({}, {"Content-Length": "2"}, {"Content-Length": "not-a-number"}):
            response = SyntheticResponse(b" " * 100, headers)
            with self.subTest(headers=headers), mock.patch.object(lo, "MAX_PROVIDER_RESPONSE_BYTES", 32), mock.patch.object(lo.urllib.request, "build_opener") as build:
                build.return_value.open.return_value = response
                with self.assertRaisesRegex(ValueError, "size limit"):
                    lo.http_json("https://example.invalid/test")
            self.assertEqual(response.read_sizes, [33])
            self.assertTrue(response.closed)

    def test_initial_insecure_scheme_rejected_before_opener(self):
        for url in ("http://example.invalid/test", "file:///test", "https://user:pass@example.invalid/test"):
            with self.subTest(url=url), mock.patch.object(lo.urllib.request, "build_opener") as build:
                with self.assertRaisesRegex(ValueError, "requires HTTPS"):
                    lo.http_json(url)
                build.assert_not_called()

    def test_redirect_downgrade_and_valid_https(self):
        handler = lo._HTTPSOnlyRedirect()
        req = urllib.request.Request("https://example.invalid/test")
        for target in ("http://example.invalid/test", "ftp://example.invalid/test"):
            with self.subTest(target=target), self.assertRaisesRegex(ValueError, "requires HTTPS"):
                handler.redirect_request(req, None, 302, "Found", {}, target)
        redirect = handler.redirect_request(req, None, 302, "Found", {}, "https://example.invalid/next")
        self.assertEqual(redirect.full_url, "https://example.invalid/next")

    def test_redirect_bodies_are_not_drained_and_relative_targets_work(self):
        handler = lo._HTTPSOnlyRedirect()
        req = urllib.request.Request("https://example.invalid/test")
        req.timeout = 8
        handler.parent = mock.Mock()
        result = mock.Mock()
        handler.parent.open.return_value = result
        body = SyntheticResponse(b"synthetic redirect body")
        self.assertIs(handler.http_error_302(req, body, 302, "Found", {"location": "/next"}), result)
        redirect = handler.parent.open.call_args.args[0]
        self.assertEqual(redirect.full_url, "https://example.invalid/next")
        self.assertEqual(handler.parent.open.call_args.kwargs["timeout"], 8)
        self.assertEqual(body.read_sizes, [])
        self.assertTrue(body.closed)
        handler.parent.open.reset_mock()
        for target in ("http://example.invalid/next", "ftp://example.invalid/next"):
            body = SyntheticResponse(b"synthetic redirect body")
            with self.assertRaisesRegex(ValueError, "requires HTTPS"):
                handler.http_error_302(req, body, 302, "Found", {"location": target})
            self.assertEqual(body.read_sizes, [])
            self.assertTrue(body.closed)
        handler.parent.open.assert_not_called()

    def test_redirect_repeat_limit(self):
        handler = lo._HTTPSOnlyRedirect()
        req = urllib.request.Request("https://example.invalid/test")
        req.timeout = 8
        req.redirect_dict = {"https://example.invalid/next": handler.max_repeats}
        handler.parent = mock.Mock()
        body = SyntheticResponse(b"synthetic redirect body")
        with self.assertRaisesRegex(ValueError, "redirect limit"):
            handler.http_error_303(req, body, 303, "See Other", {"location": "/next"})
        self.assertTrue(body.closed)
        self.assertEqual(body.read_sizes, [])
        handler.parent.open.assert_not_called()

    def test_kugou_failure_never_retries_plaintext(self):
        with mock.patch.object(lo, "http_json", side_effect=OSError("synthetic TLS failure")) as call:
            with self.assertRaisesRegex(OSError, "synthetic TLS failure"):
                lo._kugou_get("mobilecdn.kugou.com", "/test")
            call.assert_called_once_with("https://mobilecdn.kugou.com/test", headers=lo.KUGOU_HEADERS)
        with mock.patch.object(lo, "http_json", return_value={"fixture": 1}) as call:
            self.assertEqual(lo._kugou_get("lyrics.kugou.com", "/test"), {"fixture": 1})
            call.assert_called_once_with("https://lyrics.kugou.com/test", headers=lo.KUGOU_HEADERS)


if __name__ == "__main__":
    unittest.main()
