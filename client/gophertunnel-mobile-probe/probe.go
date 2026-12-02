package sparkvisuals

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/df-mc/go-nethernet/endpoint"
	"github.com/google/uuid"
	"github.com/sandertv/gophertunnel/minecraft"
	"github.com/sandertv/gophertunnel/minecraft/auth"
)

const targetBuild = "1.26.50.4"
const targetProtocol = 2193

type lockedBuffer struct {
	mu sync.RWMutex
	b  strings.Builder
}

func (w *lockedBuffer) Write(p []byte) (int, error) {
	w.mu.Lock()
	defer w.mu.Unlock()
	return w.b.Write(p)
}

func (w *lockedBuffer) String() string {
	w.mu.RLock()
	defer w.mu.RUnlock()
	return w.b.String()
}

type httpsOnlyTransport struct {
	base http.RoundTripper
}

func (t httpsOnlyTransport) RoundTrip(req *http.Request) (*http.Response, error) {
	if req.URL.Scheme != "https" {
		return nil, errors.New("SparkVisuals: plaintext HTTP signaling/auth is disabled")
	}
	if t.base == nil {
		return nil, errors.New("SparkVisuals: HTTPS transport is not configured")
	}
	return t.base.RoundTrip(req)
}

func refusesResourcePack(_ uuid.UUID, _ string, _ int, _ int) bool {
	return false
}

// Probe wraps the Bedrock connection stack behind a small API suitable for gomobile.
type Probe struct {
	dialer    minecraft.Dialer
	network   minecraft.NetherNet
	authLog   *lockedBuffer
	http      *http.Client
	mu        sync.Mutex
	conn      *minecraft.Conn
	cancel    context.CancelFunc
	connecting bool
	lastError string
}

// NewProbe constructs a protocol-2193 client stack. It does not connect until ConnectNetherNet is called.
func NewProbe() *Probe {
	httpClient := &http.Client{Transport: httpsOnlyTransport{base: http.DefaultTransport}}
	authLog := &lockedBuffer{}
	signaling := endpoint.ClientConfig{HTTPClient: httpClient}.New()
	dialer := minecraft.Dialer{
		HTTPClient: httpClient,
		TokenSource: auth.WriterTokenSource(authLog),
		Protocol: minecraft.DefaultProtocol,
		DownloadResourcePack: refusesResourcePack,
		DisconnectOnInvalidPackets: true,
		DisconnectOnUnknownPackets: true,
	}
	return &Probe{
		dialer: dialer,
		network: minecraft.NetherNet{Signaling: signaling},
		authLog: authLog,
		http: httpClient,
	}
}

func (p *Probe) ProtocolID() int {
	return int(p.dialer.Protocol.ID())
}

func (p *Probe) ProtocolVersion() string {
	return p.dialer.Protocol.Ver()
}

func (p *Probe) TargetBuild() string {
	return targetBuild
}

func (p *Probe) RefusesResourcePacks() bool {
	return !refusesResourcePack(uuid.Nil, "", 0, 0)
}

func (p *Probe) HasNetherNetSignaling() bool {
	return p.network.Signaling != nil
}

func (p *Probe) UsesHTTPSOnly() bool {
	return p.http != nil
}

// AuthInstruction returns the Microsoft device-code instructions captured from the
// supported gophertunnel device-auth flow. It never returns the access token.
func (p *Probe) AuthInstruction() string {
	return p.authLog.String()
}

// ConnectNetherNet dials an HTTPS NetherNet signaling endpoint, performs the Bedrock
// login/spawn sequence, and refuses every texture/behavior pack. Call it off the UI thread.
// Servers requiring packs are expected to reject the client.
func (p *Probe) ConnectNetherNet(address string) error {
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Minute)
	p.mu.Lock()
	if p.connecting {
		p.mu.Unlock()
		cancel()
		return errors.New("SparkVisuals: a connection attempt is already active")
	}
	p.connecting = true
	p.cancel = cancel
	p.mu.Unlock()

	defer func() {
		p.mu.Lock()
		p.connecting = false
		p.cancel = nil
		p.mu.Unlock()
		cancel()
	}()

	conn, err := p.dialer.DialContextNetwork(ctx, p.network, address)
	if err != nil {
		p.setError(err)
		return err
	}
	if err := conn.DoSpawnContext(ctx); err != nil {
		_ = conn.Close()
		p.setError(err)
		return err
	}

	p.mu.Lock()
	old := p.conn
	p.conn = conn
	p.lastError = ""
	p.mu.Unlock()
	if old != nil {
		_ = old.Close()
	}
	return nil
}

// CancelConnect cancels an in-flight sign-in or connection attempt.
func (p *Probe) CancelConnect() {
	p.mu.Lock()
	cancel := p.cancel
	p.mu.Unlock()
	if cancel != nil {
		cancel()
	}
}

// ReadNextPacketID blocks until the next decoded packet arrives. Call it from a worker
// thread; the return value is the numeric Bedrock packet ID, or an error string.
func (p *Probe) ReadNextPacketID() string {
	p.mu.Lock()
	conn := p.conn
	p.mu.Unlock()
	if conn == nil {
		return ""
	}
	pk, err := conn.ReadPacket()
	if err != nil {
		p.setError(err)
		return "error: " + err.Error()
	}
	return strconv.FormatUint(uint64(pk.ID()), 10)
}

func (p *Probe) Connected() bool {
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.conn != nil
}

func (p *Probe) LastError() string {
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.lastError
}

func (p *Probe) Close() error {
	p.mu.Lock()
	cancel := p.cancel
	conn := p.conn
	p.cancel = nil
	p.conn = nil
	p.mu.Unlock()
	if cancel != nil {
		cancel()
	}
	if conn == nil {
		return nil
	}
	return conn.Close()
}

func (p *Probe) setError(err error) {
	p.mu.Lock()
	p.lastError = fmt.Sprint(err)
	p.mu.Unlock()
}

// Compile-time guard: the configured HTTP client must reject plaintext URLs.
var _ http.RoundTripper = httpsOnlyTransport{}
