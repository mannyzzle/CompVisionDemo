const containerStyle: React.CSSProperties = {
  flex: '1 1 60%',
  minWidth: 0,
  background: '#0d0e12',
  borderRadius: '8px',
  overflow: 'hidden',
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  border: '1px solid #2e303a',
};

const imageStyle: React.CSSProperties = {
  width: '100%',
  height: '100%',
  objectFit: 'contain',
};

const placeholderStyle: React.CSSProperties = {
  color: '#6b7280',
  fontSize: '14px',
  padding: '40px',
  textAlign: 'center',
};

interface Props {
  frameBase64: string | null;
}

export function VideoFeed({ frameBase64 }: Props) {
  const src = frameBase64
    ? `data:image/jpeg;base64,${frameBase64}`
    : undefined;

  return (
    <div style={containerStyle}>
      {src ? (
        <img src={src} alt="Camera feed" style={imageStyle} />
      ) : (
        <div style={placeholderStyle}>
          No video signal — waiting for camera feed
        </div>
      )}
    </div>
  );
}
