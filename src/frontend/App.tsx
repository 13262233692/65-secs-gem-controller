import React from 'react';
import { ConnectionPanel } from './components/ConnectionPanel';
import { MessageLog } from './components/MessageLog';
import { SecsTreeViewer } from './components/SecsTreeViewer';
import { useHsmsBridge } from './hooks/useHsmsBridge';
import './App.css';

export function App() {
  const bridge = useHsmsBridge();

  return (
    <div className="app">
      <header className="app-header">
        <h1>SECS/GEM Controller</h1>
        <span className="subtitle">HSMS Protocol · SECS-II Decoder</span>
      </header>
      <div className="app-body">
        <aside className="sidebar">
          <ConnectionPanel
            status={bridge.connectionStatus}
            config={bridge.config}
            onConnect={bridge.connect}
            onDisconnect={bridge.disconnect}
            onConfigChange={bridge.updateConfig}
          />
        </aside>
        <main className="main-content">
          <MessageLog messages={bridge.messages} />
          {bridge.selectedMessage && (
            <SecsTreeViewer data={bridge.selectedMessage} />
          )}
        </main>
      </div>
    </div>
  );
}
