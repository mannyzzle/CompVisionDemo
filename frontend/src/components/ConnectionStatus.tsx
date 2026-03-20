import type { ConnectionStatus as Status } from '../types';

const containerStyle: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  gap: '8px',
  padding: '12px 24px',
  borderBottom: '1px solid #2e303a',
  background: '#1e1f28',
  fontSize: '13px',
};

const dotStyle = (status: Status): React.CSSProperties => ({
  width: '8px',
  height: '8px',
  borderRadius: '50%',
  background:
    status === 'connected'
      ? '#22c55e'
      : status === 'connecting'
        ? '#facc15'
        : '#ef4444',
});

const labelStyle: React.CSSProperties = {
  color: '#9ca3af',
};

interface Props {
  status: Status;
}

export function ConnectionStatus({ status }: Props) {
  return (
    <div style={containerStyle}>
      <div style={dotStyle(status)} />
      <span style={labelStyle}>
        WebSocket: {status}
      </span>
    </div>
  );
}
