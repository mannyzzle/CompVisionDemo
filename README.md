# CompVisionDemo

Real-time dual-object color tracking dashboard — a computer vision system built with Rust and React that simulates surgical instrument tracking.

Track two colored objects (blue and green) via webcam, compute surgical-relevant metrics (velocity, tremor, smoothness, workspace bounds), and visualize everything in a live dashboard.

## Architecture

```
┌─────────────────────────┐         ┌──────────────────────────┐
│   Rust Backend (:3001)  │         │  React Frontend (:5173)  │
│                         │         │                          │
│  ┌───────────────────┐  │  WS/JSON│  ┌────────────────────┐  │
│  │ OpenCV Capture     │──┼────────┼─→│ useWebSocket hook  │  │
│  │ (dedicated thread) │  │        │  └────────┬───────────┘  │
│  └────────┬──────────┘  │        │           │              │
│           │              │        │  ┌────────▼───────────┐  │
│  ┌────────▼──────────┐  │        │  │ VideoFeed          │  │
│  │ DualTracker        │  │        │  │ TelemetryPanel     │  │
│  │ (HSV + contours)   │  │        │  │ AlertBar           │  │
│  └────────┬──────────┘  │        │  └────────────────────┘  │
│           │              │        │                          │
│  ┌────────▼──────────┐  │        │                          │
│  │ Broadcast Channel  │  │        │                          │
│  │ (tokio::broadcast) │  │        │                          │
│  └───────────────────┘  │        │                          │
└─────────────────────────┘         └──────────────────────────┘
```

**Backend** (Rust/Axum): Captures webcam via OpenCV on a dedicated OS thread, runs HSV color tracking, computes metrics, streams base64 JPEG frames + telemetry JSON over WebSocket.

**Frontend** (React/Vite/TypeScript): Connects via WebSocket, displays live camera feed, per-object telemetry (position, velocity, acceleration, tremor, smoothness), and alerts (collision warning, out-of-bounds).

## Prerequisites

- **Rust** (1.82+): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js** (20+): [nodejs.org](https://nodejs.org)
- **OpenCV** (4.x): `brew install opencv` (macOS)
- **Webcam**: Built-in or USB camera

## Quick Start

```bash
# 1. Clone the repo
git clone <repo-url> && cd CompVisionDemo

# 2. Start the backend (terminal 1)
cd backend
cargo run

# 3. Start the frontend (terminal 2)
cd frontend
npm install
npm run dev

# 4. Open the dashboard
open http://localhost:5173
```

Hold a **blue** and **green** object (pen caps, markers, tape) in front of the camera to see tracking in action.

## Tracking Metrics

| Metric | Description | Surgical Relevance |
|--------|-------------|--------------------|
| Position (x, y) | Centroid of tracked object in pixels | Instrument tip localization |
| Velocity | Speed in pixels/second | Movement speed monitoring |
| Acceleration | Rate of velocity change | Force estimation |
| Tremor Score | Std deviation of recent positions | Hand steadiness assessment |
| Smoothness | Inverse jerk (rate of accel change) | Surgical skill metric |
| In Bounds | Object within workspace zone | Safety boundary enforcement |
| Inter-tool Distance | Distance between two objects | Collision avoidance |

## Project Structure

```
CompVisionDemo/
├── backend/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs              # Server entry point, broadcast channel setup
│       ├── errors.rs            # Centralized error types
│       ├── routes/
│       │   ├── health.rs        # GET /health
│       │   └── ws.rs            # WebSocket telemetry stream
│       └── vision/
│           ├── types.rs         # TrackingFrame, TrackedObject, Point2D
│           ├── tracker.rs       # HSV pipeline, contour detection, metrics
│           └── capture.rs       # Camera capture loop (OS thread)
├── frontend/
│   ├── package.json
│   ├── vite.config.ts           # Dev server proxy to backend
│   └── src/
│       ├── App.tsx              # Main layout
│       ├── types/index.ts       # TypeScript interfaces
│       ├── hooks/
│       │   └── useWebSocket.ts  # WebSocket + auto-reconnect
│       └── components/
│           ├── Header.tsx
│           ├── ConnectionStatus.tsx
│           ├── VideoFeed.tsx
│           ├── TelemetryPanel.tsx
│           └── AlertBar.tsx
└── README.md
```

## Default Color Targets

| Color | HSV Low | HSV High | Good objects to use |
|-------|---------|----------|---------------------|
| Blue  | (100, 100, 50) | (130, 255, 255) | Blue pen cap, marker, tape |
| Green | (40, 50, 50) | (80, 255, 255) | Green pen cap, marker, tape |

Tracking works best with brightly colored, solid-color objects under consistent indoor lighting.

## Tech Stack

- **Backend**: Rust, Axum 0.8, Tokio, OpenCV 4.x, tower-http (CORS), tracing
- **Frontend**: React 19, Vite 8, TypeScript 5
- **Communication**: WebSocket (JSON + base64 JPEG frames)
