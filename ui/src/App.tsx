import { MainLayout } from '@/components'
import { useAppStore } from '@/store'
import {
  SessionsPage,
  MessagesPage,
  TasksPage,
  StatePage,
  LocksPage,
  StatusPage,
  EnterprisePage,
} from '@/pages'

function App() {
  const currentTab = useAppStore((state) => state.currentTab)

  return (
    <MainLayout>
      {currentTab === 'sessions' && <SessionsPage />}
      {currentTab === 'messages' && <MessagesPage />}
      {currentTab === 'tasks' && <TasksPage />}
      {currentTab === 'state' && <StatePage />}
      {currentTab === 'locks' && <LocksPage />}
      {currentTab === 'status' && <StatusPage />}
      {currentTab === 'enterprise' && <EnterprisePage />}
    </MainLayout>
  )
}

export default App
