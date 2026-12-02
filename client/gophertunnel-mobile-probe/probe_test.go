package sparkvisuals

import (
	"net/http"
	"testing"
)

func TestPinnedProtocolAndTarget(t *testing.T) {
	p := NewProbe()
	if got := p.ProtocolID(); got != targetProtocol {
		t.Fatalf("protocol ID = %d, want %d", got, targetProtocol)
	}
	if got := p.ProtocolVersion(); got != "1.26.50" {
		t.Fatalf("protocol version = %q, want 1.26.50", got)
	}
	if got := p.TargetBuild(); got != targetBuild {
		t.Fatalf("target build = %q, want %q", got, targetBuild)
	}
}

func TestAllResourcePacksAreRefused(t *testing.T) {
	if NewProbe().RefusesResourcePacks() != true {
		t.Fatal("resource pack callback must refuse all texture and behavior packs")
	}
}

func TestNetherNetSignalingIsConfigured(t *testing.T) {
	if !NewProbe().HasNetherNetSignaling() {
		t.Fatal("NetherNet endpoint signaling must be configured")
	}
}

func TestPlainHTTPIsRejectedWithoutNetworkAccess(t *testing.T) {
	transport := httpsOnlyTransport{base: http.DefaultTransport}
	req, err := http.NewRequest(http.MethodGet, "http://example.invalid", nil)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := transport.RoundTrip(req); err == nil {
		t.Fatal("plaintext HTTP must be rejected")
	}
}
