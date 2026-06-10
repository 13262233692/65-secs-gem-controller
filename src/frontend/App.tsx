import React from 'react';
import { ConnectionPanel } from './components/ConnectionPanel';
import { MessageLog } from './components/MessageLog';
import { SecsTreeViewer } from './components/SecsTreeViewer';
import { MessageComposer } from './components/MessageComposer';
import { useHsmsBridge } from './hooks/useHsmsBridge';
import './App.css';

export function App() {
  const bridge = useHsmsBridge();
  const isConnected = bridge.connectionStatus.state === 'SELECTED' || bridge.connectionStatus.state === 'CONNECTED';

  return (
    <div className="app">
      <header className="app-header">
        <h1>SECS/GEM Controller</h1>
        <span className="subtitle">HSMS Protocol · SECS-II Codec · Recipe Control</span>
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
          <div className="main-panels">
            <div className="panel-left">
              <MessageLog messages={bridge.messages} />
              {bridge.selectedMessage && (
                <SecsTreeViewer data={bridge.selectedMessage} />
              )}
            </div>
            <div className="panel-right">
              <MessageComposer
                onSendS2F41={bridge.sendS2F41}
                onSendS7F3={bridge.sendS7F3}
                onEncode={bridge.encodeSecs2}
                onBuildAndEncode={bridge.buildAndEncode}
                connected={isConnected}
              />
            </div>
          </div>
        </main>
      </div>
    </div>
  );
}
