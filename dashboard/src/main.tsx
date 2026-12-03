import React from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";

const workloads = [
  { name: "CPU parallel", ordinary: 100, cluster: 32.22, note: "Illustrative 8-node model" },
  { name: "Communication bound", ordinary: 100, cluster: 111.4, note: "Illustrative 8-node model" }
];

function Metric({ label, value, detail }: { label: string; value: string; detail: string }) {
  return <article className="metric"><span className="eyebrow">{label}</span><strong>{value}</strong><small>{detail}</small></article>;
}

function App() {
  return <div className="shell">
    <aside className="rail">
      <a className="brand" href="#overview"><span className="brand-mark">C</span><span>CRUSADE<span className="muted">/NET</span></span></a>
      <div className="rail-label">CONTROL</div>
      <a className="nav active" href="#overview"><span>◫</span> Overview</a>
      <a className="nav" href="#topology"><span>⌘</span> Topology</a>
      <a className="nav" href="#experiments"><span>⌁</span> Experiments</a>
      <a className="nav" href="#benchmarks"><span>▥</span> Benchmarks</a>
      <div className="rail-bottom"><div className="status-dot"></div><div><b>Research mode</b><small>Phase 01 · Simulator</small></div></div>
    </aside>

    <main id="overview" className="main">
      <header className="topbar"><div className="breadcrumb">CRUSADE-NET <span>/</span> CONTROL PLANE</div><div className="top-meta"><span className="live-indicator"></span> STATIC RESEARCH VIEW <span className="version">v0.1.0</span></div></header>
      <section className="intro">
        <div><div className="kicker">HETEROGENEOUS COMPUTING RESEARCH / 001</div><h1>Compute, <em>coordinated.</em></h1><p>A control surface for workload-aware scheduling research across heterogeneous machines.</p></div>
        <div className="phase-stamp"><span>IMPLEMENTATION PHASE</span><b>01</b><small>DISCRETE-EVENT SIMULATOR</small></div>
      </section>

      <section className="notice"><span className="notice-icon">i</span><div><b>Backend not connected</b><p>This deployment is a static dashboard preview. No coordinator, worker agents, live cluster metrics or remote execution endpoint is configured.</p></div><span className="notice-tag">OFFLINE</span></section>

      <section className="metrics">
        <Metric label="Runtime state" value="SIMULATOR" detail="Discrete-event model only" />
        <Metric label="Worker agents" value="0" detail="No hosts registered" />
        <Metric label="Execution backend" value="PLANNED" detail="CPU / GPU services not deployed" />
        <Metric label="Benchmark source" value="MODEL" detail="Synthetic scenario assumptions" />
      </section>

      <section className="section" id="topology">
        <div className="section-head"><div><div className="kicker">01 / SYSTEM MODEL</div><h2>Execution topology</h2></div><span className="subtle">TARGET ARCHITECTURE · NOT LIVE</span></div>
        <div className="topology">
          <div className="node browser"><span className="node-icon">▣</span><b>Browser control plane</b><small>Configuration · monitoring</small><label>THIS DASHBOARD</label></div>
          <div className="connector"><i></i><span>API / events</span></div>
          <div className="node coordinator"><span className="node-icon">⌘</span><b>Coordinator</b><small>Graph planning · scheduling</small><label>PLANNED SERVICE</label></div>
          <div className="branch"><span></span><span></span></div>
          <div className="workers">
            <div className="node worker"><span className="node-icon">▤</span><b>CPU workers</b><small>Host execution</small><label>PLANNED</label></div>
            <div className="node worker"><span className="node-icon">▧</span><b>GPU workers</b><small>Accelerator execution</small><label>PLANNED</label></div>
            <div className="node worker"><span className="node-icon">⇄</span><b>Data plane</b><small>Transfer · locality</small><label>PLANNED</label></div>
          </div>
        </div>
        <p className="footnote">The topology represents the intended system boundary. Browser tabs do not contribute remote CPU or GPU capacity.</p>
      </section>

      <section className="section" id="benchmarks">
        <div className="section-head"><div><div className="kicker">02 / PERFORMANCE LANDSCAPE</div><h2>Single PC vs. cluster</h2></div><span className="subtle">ILLUSTRATIVE MODEL · SECONDS</span></div>
        <div className="chart-card">
          <div className="chart-title"><div><b>Normalized makespan</b><small>Ordinary PC baseline = 100 seconds</small></div><div className="legend"><span className="legend-a"></span> Ordinary PC <span className="legend-b"></span> 8-PC model</div></div>
          {workloads.map((w) => <div className="bar-group" key={w.name}><div className="bar-label"><b>{w.name}</b><small>{w.note}</small></div><div className="bars"><div className="bar-row"><span>PC</span><div className="track"><i className="bar ordinary" style={{width:"89.8%"}}></i></div><b>100.0s</b></div><div className="bar-row"><span>Cluster</span><div className="track"><i className="bar cluster" style={{width:`${Math.min(w.cluster / 111.4 * 100,100)}%`}}></i></div><b>{w.cluster.toFixed(1)}s</b></div></div></div>)}
          <div className="chart-warning">Scenario assumptions only. These values are not measurements, predictions or validated Crusade-net speedups.</div>
        </div>
      </section>

      <section className="section" id="experiments">
        <div className="section-head"><div><div className="kicker">03 / RESEARCH TRACKER</div><h2>Implementation status</h2></div><span className="subtle">REPOSITORY SNAPSHOT</span></div>
        <div className="status-list">
          <div><span className="check">✓</span><b>Discrete-event simulator</b><small>Implemented</small></div>
          <div><span className="check">✓</span><b>Scheduling policy baselines</b><small>Implemented</small></div>
          <div><span className="check">✓</span><b>Host calibration utility</b><small>Implemented · requires manual host runs</small></div>
          <div><span className="pending">○</span><b>Coordinator and real CPU workers</b><small>Planned</small></div>
          <div><span className="pending">○</span><b>Data plane and GPU backend</b><small>Planned</small></div>
          <div><span className="pending">○</span><b>Live telemetry and dashboard API</b><small>Planned</small></div>
        </div>
      </section>

      <footer><span>CRUSADE-NET / RESEARCH CONTROL PLANE</span><span>MEASURE EVERYTHING · CLAIM NOTHING UNMEASURED</span></footer>
    </main>
  </div>;
}

createRoot(document.getElementById("root")!).render(<React.StrictMode><App /></React.StrictMode>);