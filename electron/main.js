const { app, BrowserWindow, ipcMain } = require('electron');
const path = require('path');

let mainWindow = null;
let hsmsClient = null;

function loadNativeModule() {
  try {
    const nativePath = path.join(__dirname, '..', 'native', 'index.node');
    return require(nativePath);
  } catch (e) {
    try {
      return require(path.join(__dirname, '..', 'src', 'native', 'index.js'));
    } catch (e2) {
      console.error('Failed to load native module:', e2.message);
      return null;
    }
  }
}

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1440,
    height: 900,
    minWidth: 1024,
    minHeight: 600,
    title: 'SECS/GEM Controller',
    backgroundColor: '#0a0e1a',
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
    },
  });

  const isDev = !app.isPackaged;
  if (isDev) {
    mainWindow.loadURL('http://localhost:3000');
    mainWindow.webContents.openDevTools({ mode: 'detach' });
  } else {
    mainWindow.loadFile(path.join(__dirname, '..', 'dist', 'index.html'));
  }

  mainWindow.on('closed', () => {
    mainWindow = null;
  });
}

function setupIpcHandlers(nativeModule) {
  ipcMain.handle('hsms:connect', async (_event, config) => {
    if (!nativeModule) {
      return { error: 'Native module not loaded' };
    }
    try {
      if (hsmsClient) {
        await hsmsClient.disconnect();
      }
      hsmsClient = new nativeModule.HsmsClient(config);
      const status = await hsmsClient.connect();
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:connectionChange', status);
      }
      return { data: status };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:disconnect', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      await hsmsClient.disconnect();
      hsmsClient = null;
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:connectionChange', {
          state: 'NOT_CONNECTED',
          messages_sent: 0,
          messages_received: 0,
        });
      }
      return { data: true };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:getStatus', async () => {
    if (!hsmsClient) {
      return {
        data: {
          state: 'NOT_CONNECTED',
          session_id: 0,
          peer_ip: '',
          peer_port: 0,
          connected_since: null,
          last_linktest: null,
          messages_sent: 0,
          messages_received: 0,
        },
      };
    }
    try {
      const status = hsmsClient.getStatus();
      return { data: status };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendMessage', async (_event, stream, functionCode, payload) => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendMessage(stream, functionCode, Buffer.from(payload));
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendSelect', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendSelect();
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendLinktest', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendLinktest();
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendS1F1', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendS1F1();
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendS1F13', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendS1F13();
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendS1F17', async () => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendS1F17();
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:decodeSecs2', async (_event, data) => {
    if (!hsmsClient) {
      if (!nativeModule) {
        return { error: 'Native module not loaded' };
      }
      try {
        const tempClient = new nativeModule.HsmsClient({
          host: '0.0.0.0',
          port: 0,
          device_id: 0,
        });
        const node = tempClient.decodeSecs2(Buffer.from(data));
        return { data: node };
      } catch (err) {
        return { error: err.message };
      }
    }
    try {
      const node = hsmsClient.decodeSecs2(Buffer.from(data));
      return { data: node };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:encodeSecs2', async (_event, node) => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const buf = hsmsClient.encodeSecs2(node);
      return { data: Array.from(Buffer.from(buf)) };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:buildAndEncode', async (_event, stream, functionCode, node) => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const result = hsmsClient.buildAndEncode(stream, functionCode, node);
      return { data: { stream: result.stream, function: result.function, payload: Array.from(Buffer.from(result.payload)) } };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendS2F41', async (_event, node) => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendS2F41(node);
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });

  ipcMain.handle('hsms:sendS7F3', async (_event, node) => {
    if (!hsmsClient) {
      return { error: 'Not connected' };
    }
    try {
      const msg = await hsmsClient.sendS7F3(node);
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('hsms:message', msg);
      }
      return { data: msg };
    } catch (err) {
      return { error: err.message };
    }
  });
}

app.whenReady().then(() => {
  const nativeModule = loadNativeModule();
  setupIpcHandlers(nativeModule);
  createWindow();

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow();
    }
  });
});

app.on('window-all-closed', () => {
  if (hsmsClient) {
    try {
      hsmsClient.disconnect();
    } catch (_) {}
  }
  if (process.platform !== 'darwin') {
    app.quit();
  }
});
