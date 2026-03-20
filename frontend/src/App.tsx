import { Header } from './components/Header';
import { ConnectionStatus } from './components/ConnectionStatus';
import { AlertBar } from './components/AlertBar';
import { VideoFeed } from './components/VideoFeed';
import { TelemetryPanel } from './components/TelemetryPanel';
import { useWebSocket } from './hooks/useWebSocket';

const appStyle: React.CSSProperties = {
  minHeight: '100vh',
  background: '#16171d',
  color: '#f3f4f6',
  fontFamily: "system-ui, 'Segoe UI', Roboto, sans-serif",
};

const mainStyle: React.CSSProperties = {
  display: 'flex',
  gap: '16px',
  padding: '16px 24px',
  alignItems: 'flex-start',
};

function App() {
  const wsUrl = `ws://${window.location.hostname}:3001/ws`;
  const { status, frame } = useWebSocket(wsUrl);

  return (
    <div style={appStyle}>
      <Header />
      <ConnectionStatus status={status} />
      {frame && <AlertBar frame={frame} />}
      <main style={mainStyle}>
        <VideoFeed frameBase64={frame?.frame_base64 ?? null} />
        <TelemetryPanel frame={frame} />
      </main>
    </div>
  );
}

export default App;
