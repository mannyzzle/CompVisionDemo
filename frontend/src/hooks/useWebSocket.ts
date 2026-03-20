import { useEffect, useRef, useState } from 'react';
import type { ConnectionStatus, TrackingFrame } from '../types';

const RECONNECT_DELAY = 2000;

export function useWebSocket(url: string) {
  const [status, setStatus] = useState<ConnectionStatus>('disconnected');
  const [frame, setFrame] = useState<TrackingFrame | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectRef = useRef<number | null>(null);

  useEffect(() => {
    function connect() {
      // Clean up any previous connection
      if (wsRef.current) {
        wsRef.current.close();
      }

      setStatus('connecting');
      const ws = new WebSocket(url);
      wsRef.current = ws;

      ws.onopen = () => {
        setStatus('connected');
      };

      ws.onclose = () => {
        setStatus('disconnected');
        wsRef.current = null;
        // Auto-reconnect after delay
        reconnectRef.current = window.setTimeout(connect, RECONNECT_DELAY);
      };

      ws.onerror = () => {
        // onclose will fire after onerror, triggering reconnect
        ws.close();
      };

      ws.onmessage = (event: MessageEvent) => {
        try {
          const data: TrackingFrame = JSON.parse(event.data);
          setFrame(data);
        } catch {
          // Malformed message — skip
        }
      };
    }

    connect();

    return () => {
      if (reconnectRef.current !== null) {
        clearTimeout(reconnectRef.current);
      }
      if (wsRef.current) {
        wsRef.current.close();
        wsRef.current = null;
      }
    };
  }, [url]);

  return { status, frame };
}
