import { ChatPage } from "./pages/ChatPage";
import { useSystemTray } from "./hooks/useSystemTray";
import "./App.css";

function App() {
  useSystemTray();

  return (
    <main className="app">
      <ChatPage />
    </main>
  );
}

export default App;
