const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('secsGem', {
  connect: (config) => ipcRenderer.invoke('hsms:connect', config),
  disconnect: () => ipcRenderer.invoke('hsms:disconnect'),
  getStatus: () => ipcRenderer.invoke('hsms:getStatus'),
  sendMessage: (stream, functionCode, payload) =>
    ipcRenderer.invoke('hsms:sendMessage', stream, functionCode, payload),
  sendSelect: () => ipcRenderer.invoke('hsms:sendSelect'),
  sendLinktest: () => ipcRenderer.invoke('hsms:sendLinktest'),
  sendS1F1: () => ipcRenderer.invoke('hsms:sendS1F1'),
  sendS1F13: () => ipcRenderer.invoke('hsms:sendS1F13'),
  sendS1F17: () => ipcRenderer.invoke('hsms:sendS1F17'),
  decodeSecs2: (data) => ipcRenderer.invoke('hsms:decodeSecs2', data),
  encodeSecs2: (node) => ipcRenderer.invoke('hsms:encodeSecs2', node),
  buildAndEncode: (stream, functionCode, node) =>
    ipcRenderer.invoke('hsms:buildAndEncode', stream, functionCode, node),
  sendS2F41: (node) => ipcRenderer.invoke('hsms:sendS2F41', node),
  sendS7F3: (node) => ipcRenderer.invoke('hsms:sendS7F3', node),

  onConnectionChange: (callback) => {
    ipcRenderer.on('hsms:connectionChange', (_event, status) => callback(status));
  },
  onMessage: (callback) => {
    ipcRenderer.on('hsms:message', (_event, message) => callback(message));
  },
  onError: (callback) => {
    ipcRenderer.on('hsms:error', (_event, error) => callback(error));
  },

  removeListeners: (channel) => {
    ipcRenderer.removeAllListeners(channel);
  },
});
