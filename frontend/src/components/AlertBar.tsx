import type { TrackingFrame } from '../types';

const alertBaseStyle: React.CSSProperties = {
  padding: '8px 24px',
  fontSize: '13px',
  fontWeight: 600,
  display: 'flex',
  alignItems: 'center',
  gap: '8px',
};

const collisionStyle: React.CSSProperties = {
  ...alertBaseStyle,
  background: 'rgba(239, 68, 68, 0.15)',
  color: '#ef4444',
  borderBottom: '1px solid rgba(239, 68, 68, 0.3)',
};

const boundsStyle: React.CSSProperties = {
  ...alertBaseStyle,
  background: 'rgba(250, 204, 21, 0.1)',
  color: '#facc15',
  borderBottom: '1px solid rgba(250, 204, 21, 0.2)',
};

interface Props {
  frame: TrackingFrame;
}

export function AlertBar({ frame }: Props) {
  const outOfBounds = frame.objects.filter((o) => o.detected && !o.in_bounds);

  if (!frame.collision_warning && outOfBounds.length === 0) {
    return null;
  }

  return (
    <>
      {frame.collision_warning && (
        <div style={collisionStyle}>
          COLLISION WARNING — Tools too close
          ({frame.inter_tool_distance.toFixed(0)}px)
        </div>
      )}
      {outOfBounds.map((obj) => (
        <div key={obj.id} style={boundsStyle}>
          OUT OF BOUNDS — {obj.color_name} instrument outside workspace
        </div>
      ))}
    </>
  );
}
