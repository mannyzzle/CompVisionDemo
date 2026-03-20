/** Possible states for the WebSocket connection */
export type ConnectionStatus = 'connected' | 'disconnected' | 'connecting';

/** A 2D point representing position or velocity in pixel coordinates */
export interface Point2D {
  x: number;
  y: number;
}

/** Tracking data for a single colored object ("surgical instrument") */
export interface TrackedObject {
  id: number;
  detected: boolean;
  position: Point2D | null;
  velocity: Point2D | null;
  acceleration: number;
  tremor_score: number;
  smoothness: number;
  in_bounds: boolean;
  color_name: string;
}

/** A complete frame of tracking data, received over WebSocket ~15fps */
export interface TrackingFrame {
  timestamp_ms: number;
  frame_base64: string;
  objects: TrackedObject[];
  inter_tool_distance: number;
  collision_warning: boolean;
}
