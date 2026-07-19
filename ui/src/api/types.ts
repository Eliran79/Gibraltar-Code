// Session Types
export type SessionHealth = 'healthy' | 'stale' | 'dead'

export interface Session {
  id: string
  name: string
  project_dir: string
  registered_at: string
  last_heartbeat: string
  health: SessionHealth
  capabilities?: string[]
  metadata?: Record<string, unknown>
}

// Message Types
export interface Message {
  id: string
  from: string
  to: string
  content: string
  timestamp: string
  read: boolean
  priority?: 'low' | 'normal' | 'high' | 'urgent'
  thread_id?: string
  metadata?: Record<string, unknown>
}

export interface SendMessageRequest {
  to: string
  content: string
  priority?: 'low' | 'normal' | 'high' | 'urgent'
  thread_id?: string
}

// Task Types
export type TaskStatus = 'pending' | 'in_progress' | 'completed' | 'failed' | 'cancelled'
export type TaskPriority = 'low' | 'medium' | 'high' | 'critical'

export interface Task {
  id: string
  title: string
  description?: string
  status: TaskStatus
  priority: TaskPriority
  assignee?: string
  creator: string
  created_at: string
  updated_at: string
  due_date?: string
  result?: string
  dependencies?: string[]
  tags?: string[]
}

export interface CreateTaskRequest {
  title: string
  description?: string
  priority?: TaskPriority
  assignee?: string
  due_date?: string
  dependencies?: string[]
  tags?: string[]
}

export interface UpdateTaskRequest {
  status?: TaskStatus
  result?: string
  assignee?: string
  priority?: TaskPriority
}

// State Types
export interface StateEntry {
  key: string
  value: unknown
  updated_at: string
  updated_by?: string
  ttl?: number
}

// Lock Types
export interface Lock {
  resource: string
  holder: string
  acquired_at: string
  expires_at?: string
  metadata?: Record<string, unknown>
}

export interface Barrier {
  name: string
  required_count: number
  current_count: number
  participants: string[]
  created_at: string
}

// Status Types
export interface SystemStatus {
  version: string
  uptime_seconds: number
  session_count: number
  message_count: number
  task_count: number
  storage_path: string
  healthy: boolean
}

export interface HealthCheck {
  status: 'ok' | 'degraded' | 'error'
  checks: Record<string, { status: 'ok' | 'error'; message?: string }>
}

// Enterprise Types
export interface EnterpriseInfo {
  licensed: boolean
  license_type?: 'trial' | 'team' | 'enterprise'
  expires_at?: string
  features: string[]
  seats_used?: number
  seats_total?: number
  last_sync?: string
}

// API Response Types
export interface ApiError {
  error: string
  message: string
  details?: Record<string, unknown>
}

export interface PaginatedResponse<T> {
  data: T[]
  total: number
  page: number
  per_page: number
  has_more: boolean
}
