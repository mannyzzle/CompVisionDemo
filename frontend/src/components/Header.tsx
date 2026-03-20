const headerStyle: React.CSSProperties = {
  padding: '20px 24px',
  borderBottom: '1px solid #2e303a',
  background: '#1a1b23',
};

const titleStyle: React.CSSProperties = {
  margin: 0,
  fontSize: '20px',
  fontWeight: 600,
  color: '#f3f4f6',
  letterSpacing: '-0.3px',
};

const subtitleStyle: React.CSSProperties = {
  margin: '4px 0 0',
  fontSize: '13px',
  color: '#9ca3af',
};

export function Header() {
  return (
    <header style={headerStyle}>
      <h1 style={titleStyle}>Surgical Robot Telemetry Dashboard</h1>
      <p style={subtitleStyle}>CompVision Demo — Real-time Monitoring</p>
    </header>
  );
}
