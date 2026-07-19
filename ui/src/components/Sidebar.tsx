import { useAppStore, type Tab } from '@/store'
import { cn } from '@/lib/utils'
import {
  Users,
  MessageSquare,
  ListTodo,
  Database,
  Lock,
  Activity,
  Building2,
  Moon,
  Sun,
  Monitor,
  PanelLeftClose,
  PanelLeft,
} from 'lucide-react'
import { Button } from './ui'

interface NavItem {
  id: Tab
  label: string
  icon: React.ElementType
  description: string
}

const navItems: NavItem[] = [
  { id: 'sessions', label: 'Sessions', icon: Users, description: 'Active sessions' },
  { id: 'messages', label: 'Messages', icon: MessageSquare, description: 'Inter-session messages' },
  { id: 'tasks', label: 'Tasks', icon: ListTodo, description: 'Task delegation' },
  { id: 'state', label: 'State', icon: Database, description: 'Shared key-value store' },
  { id: 'locks', label: 'Locks', icon: Lock, description: 'Resource locks & barriers' },
]

const adminItems: NavItem[] = [
  { id: 'status', label: 'Status', icon: Activity, description: 'System health' },
  { id: 'enterprise', label: 'Enterprise', icon: Building2, description: 'License & sync' },
]

export function Sidebar() {
  const { currentTab, setCurrentTab, theme, setTheme, sidebarOpen, toggleSidebar } = useAppStore()

  const handleThemeToggle = () => {
    const themes: Array<'light' | 'dark' | 'system'> = ['light', 'dark', 'system']
    const currentIndex = themes.indexOf(theme)
    const nextIndex = (currentIndex + 1) % themes.length
    setTheme(themes[nextIndex])
  }

  const ThemeIcon = theme === 'dark' ? Moon : theme === 'light' ? Sun : Monitor

  return (
    <aside
      className={cn(
        'flex h-screen flex-col border-r border-neutral-200 bg-white transition-all duration-300 dark:border-neutral-800 dark:bg-neutral-900',
        sidebarOpen ? 'w-64' : 'w-16'
      )}
    >
      {/* Header */}
      <div className="flex h-16 items-center justify-between border-b border-neutral-200 px-4 dark:border-neutral-800">
        {sidebarOpen && (
          <div className="flex items-center gap-2">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary-600 text-white">
              <Lock className="h-4 w-4" />
            </div>
            <span className="font-semibold">Gibraltar-Code</span>
          </div>
        )}
        <Button variant="ghost" size="icon" onClick={toggleSidebar}>
          {sidebarOpen ? <PanelLeftClose className="h-5 w-5" /> : <PanelLeft className="h-5 w-5" />}
        </Button>
      </div>

      {/* Navigation */}
      <nav className="flex-1 overflow-y-auto p-2">
        <div className="space-y-1">
          {navItems.map((item) => (
            <NavButton
              key={item.id}
              item={item}
              isActive={currentTab === item.id}
              isCollapsed={!sidebarOpen}
              onClick={() => setCurrentTab(item.id)}
            />
          ))}
        </div>

        {/* Admin Section */}
        <div className="mt-6">
          {sidebarOpen && (
            <p className="mb-2 px-3 text-xs font-medium uppercase tracking-wider text-neutral-500">
              Admin
            </p>
          )}
          <div className="space-y-1">
            {adminItems.map((item) => (
              <NavButton
                key={item.id}
                item={item}
                isActive={currentTab === item.id}
                isCollapsed={!sidebarOpen}
                onClick={() => setCurrentTab(item.id)}
              />
            ))}
          </div>
        </div>
      </nav>

      {/* Footer */}
      <div className="border-t border-neutral-200 p-2 dark:border-neutral-800">
        <Button
          variant="ghost"
          className={cn('w-full', sidebarOpen ? 'justify-start' : 'justify-center')}
          onClick={handleThemeToggle}
        >
          <ThemeIcon className="h-5 w-5" />
          {sidebarOpen && (
            <span className="ml-2 capitalize">{theme}</span>
          )}
        </Button>
      </div>
    </aside>
  )
}

interface NavButtonProps {
  item: NavItem
  isActive: boolean
  isCollapsed: boolean
  onClick: () => void
}

function NavButton({ item, isActive, isCollapsed, onClick }: NavButtonProps) {
  const Icon = item.icon

  return (
    <button
      onClick={onClick}
      className={cn(
        'flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm transition-colors',
        isCollapsed && 'justify-center',
        isActive
          ? 'bg-primary-100 text-primary-700 dark:bg-primary-900/50 dark:text-primary-300'
          : 'text-neutral-600 hover:bg-neutral-100 hover:text-neutral-900 dark:text-neutral-400 dark:hover:bg-neutral-800 dark:hover:text-neutral-100'
      )}
      title={isCollapsed ? item.label : undefined}
    >
      <Icon className="h-5 w-5 shrink-0" />
      {!isCollapsed && (
        <div className="flex-1 text-left">
          <span className="font-medium">{item.label}</span>
        </div>
      )}
    </button>
  )
}
