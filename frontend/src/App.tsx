import { Header } from './components/Header';
import { ConnectionStatus } from './components/ConnectionStatus';

const appStyle: React.CSSProperties = {
  minHeight: '100vh',
  background: '#16171d',
  color: '#f3f4f6',
  fontFamily: "system-ui, 'Segoe UI', Roboto, sans-serif",
};

const mainStyle: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  padding: '80px 24px',
  color: '#6b7280',
  fontSize: '14px',
};

function App() {
  return (
    <div style={appStyle}>
      <Header />
      <ConnectionStatus status="disconnected" />
      <main style={mainStyle}>
        Telemetry panels will appear here in Phase 2
      </main>
    </div>
  );
}

export default App;
