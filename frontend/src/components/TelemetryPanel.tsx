import type { TrackingFrame, TrackedObject } from '../types';

const panelStyle: React.CSSProperties = {
  flex: '1 1 40%',
  minWidth: '280px',
  display: 'flex',
  flexDirection: 'column',
  gap: '12px',
};

const cardStyle: React.CSSProperties = {
  background: '#1e1f28',
  borderRadius: '8px',
  border: '1px solid #2e303a',
  padding: '16px',
};

const cardTitleStyle: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  gap: '8px',
  marginBottom: '12px',
  fontSize: '13px',
  fontWeight: 600,
  color: '#f3f4f6',
  textTransform: 'uppercase' as const,
  letterSpacing: '0.5px',
};

const colorDotStyle = (color: string): React.CSSProperties => ({
  width: '10px',
  height: '10px',
  borderRadius: '50%',
  background: color === 'blue' ? '#3b82f6' : '#22c55e',
});

const rowStyle: React.CSSProperties = {
  display: 'flex',
  justifyContent: 'space-between',
  padding: '4px 0',
  fontSize: '12px',
  borderBottom: '1px solid #2e303a',
};

const labelStyle: React.CSSProperties = {
  color: '#9ca3af',
};

const valueStyle: React.CSSProperties = {
  color: '#f3f4f6',
  fontFamily: 'ui-monospace, monospace',
};

const notDetectedStyle: React.CSSProperties = {
  color: '#6b7280',
  fontSize: '12px',
  textAlign: 'center',
  padding: '12px',
};

const sharedCardStyle: React.CSSProperties = {
  ...cardStyle,
};

const sharedTitleStyle: React.CSSProperties = {
  ...cardTitleStyle,
  color: '#9ca3af',
};

function tremorColor(score: number): string {
  if (score < 5) return '#22c55e';   // green — stable
  if (score < 15) return '#facc15';  // yellow — moderate
  return '#ef4444';                   // red — high tremor
}

function ObjectCard({ obj }: { obj: TrackedObject }) {
  return (
    <div style={cardStyle}>
      <div style={cardTitleStyle}>
        <div style={colorDotStyle(obj.color_name)} />
        {obj.color_name} instrument
      </div>

      {!obj.detected ? (
        <div style={notDetectedStyle}>Not detected</div>
      ) : (
        <>
          <div style={rowStyle}>
            <span style={labelStyle}>Position</span>
            <span style={valueStyle}>
              ({obj.position?.x.toFixed(0)}, {obj.position?.y.toFixed(0)})
            </span>
          </div>
          <div style={rowStyle}>
            <span style={labelStyle}>Velocity</span>
            <span style={valueStyle}>
              {obj.velocity
                ? `${Math.sqrt(obj.velocity.x ** 2 + obj.velocity.y ** 2).toFixed(1)} px/s`
                : '---'}
            </span>
          </div>
          <div style={rowStyle}>
            <span style={labelStyle}>Acceleration</span>
            <span style={valueStyle}>{obj.acceleration.toFixed(1)} px/s²</span>
          </div>
          <div style={rowStyle}>
            <span style={labelStyle}>Tremor</span>
            <span style={{ ...valueStyle, color: tremorColor(obj.tremor_score) }}>
              {obj.tremor_score.toFixed(2)}
            </span>
          </div>
          <div style={rowStyle}>
            <span style={labelStyle}>Smoothness</span>
            <span style={valueStyle}>{obj.smoothness.toFixed(3)}</span>
          </div>
          <div style={{ ...rowStyle, borderBottom: 'none' }}>
            <span style={labelStyle}>In bounds</span>
            <span style={{ ...valueStyle, color: obj.in_bounds ? '#22c55e' : '#ef4444' }}>
              {obj.in_bounds ? 'Yes' : 'OUT'}
            </span>
          </div>
        </>
      )}
    </div>
  );
}

interface Props {
  frame: TrackingFrame | null;
}

export function TelemetryPanel({ frame }: Props) {
  if (!frame) {
    return (
      <div style={panelStyle}>
        <div style={cardStyle}>
          <div style={notDetectedStyle}>Waiting for telemetry data...</div>
        </div>
      </div>
    );
  }

  return (
    <div style={panelStyle}>
      {frame.objects.map((obj) => (
        <ObjectCard key={obj.id} obj={obj} />
      ))}

      <div style={sharedCardStyle}>
        <div style={sharedTitleStyle}>Coordination</div>
        <div style={rowStyle}>
          <span style={labelStyle}>Inter-tool distance</span>
          <span style={valueStyle}>{frame.inter_tool_distance.toFixed(1)} px</span>
        </div>
        <div style={{ ...rowStyle, borderBottom: 'none' }}>
          <span style={labelStyle}>Collision risk</span>
          <span style={{
            ...valueStyle,
            color: frame.collision_warning ? '#ef4444' : '#22c55e',
          }}>
            {frame.collision_warning ? 'WARNING' : 'Clear'}
          </span>
        </div>
      </div>
    </div>
  );
}
