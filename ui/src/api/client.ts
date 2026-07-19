import type {
  Session,
  Message,
  SendMessageRequest,
  Task,
  CreateTaskRequest,
  UpdateTaskRequest,
  StateEntry,
  Lock,
  Barrier,
  SystemStatus,
  HealthCheck,
  EnterpriseInfo,
  ApiError,
} from './types'

const API_BASE = '/api'

class ApiClient {
  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<T> {
    const url = `${API_BASE}${endpoint}`
    const response = await fetch(url, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...options.headers,
      },
    })

    if (!response.ok) {
      const error: ApiError = await response.json().catch(() => ({
        error: 'unknown_error',
        message: response.statusText,
      }))
      throw new Error(error.message || 'Request failed')
    }

    // Handle 204 No Content
    if (response.status === 204) {
      return undefined as T
    }

    return response.json()
  }

  // Sessions
  async getSessions(): Promise<Session[]> {
    return this.request('/sessions')
  }

  async getSession(id: string): Promise<Session> {
    return this.request(`/sessions/${id}`)
  }

  async deleteSession(id: string): Promise<void> {
    return this.request(`/sessions/${id}`, { method: 'DELETE' })
  }

  // Messages
  async getMessages(filters?: { to?: string; from?: string }): Promise<Message[]> {
    const params = new URLSearchParams()
    if (filters?.to) params.set('to', filters.to)
    if (filters?.from) params.set('from', filters.from)
    const query = params.toString()
    return this.request(`/messages${query ? `?${query}` : ''}`)
  }

  async getMessage(id: string): Promise<Message> {
    return this.request(`/messages/${id}`)
  }

  async sendMessage(request: SendMessageRequest): Promise<Message> {
    return this.request('/messages', {
      method: 'POST',
      body: JSON.stringify(request),
    })
  }

  async deleteMessage(id: string): Promise<void> {
    return this.request(`/messages/${id}`, { method: 'DELETE' })
  }

  // Tasks
  async getTasks(filters?: { status?: string; assignee?: string }): Promise<Task[]> {
    const params = new URLSearchParams()
    if (filters?.status) params.set('status', filters.status)
    if (filters?.assignee) params.set('assignee', filters.assignee)
    const query = params.toString()
    return this.request(`/tasks${query ? `?${query}` : ''}`)
  }

  async getTask(id: string): Promise<Task> {
    return this.request(`/tasks/${id}`)
  }

  async createTask(request: CreateTaskRequest): Promise<Task> {
    return this.request('/tasks', {
      method: 'POST',
      body: JSON.stringify(request),
    })
  }

  async updateTask(id: string, request: UpdateTaskRequest): Promise<Task> {
    return this.request(`/tasks/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(request),
    })
  }

  async deleteTask(id: string): Promise<void> {
    return this.request(`/tasks/${id}`, { method: 'DELETE' })
  }

  // State
  async getState(): Promise<StateEntry[]> {
    return this.request('/state')
  }

  async getStateValue(key: string): Promise<StateEntry> {
    return this.request(`/state/${encodeURIComponent(key)}`)
  }

  async setStateValue(key: string, value: unknown): Promise<StateEntry> {
    return this.request(`/state/${encodeURIComponent(key)}`, {
      method: 'PUT',
      body: JSON.stringify({ value }),
    })
  }

  async deleteStateValue(key: string): Promise<void> {
    return this.request(`/state/${encodeURIComponent(key)}`, { method: 'DELETE' })
  }

  // Locks
  async getLocks(): Promise<Lock[]> {
    return this.request('/locks')
  }

  async getBarriers(): Promise<Barrier[]> {
    return this.request('/barriers')
  }

  // Status
  async getStatus(): Promise<SystemStatus> {
    return this.request('/status')
  }

  async getHealth(): Promise<HealthCheck> {
    return this.request('/health')
  }

  // Enterprise
  async getEnterpriseInfo(): Promise<EnterpriseInfo> {
    return this.request('/enterprise')
  }

  async triggerSync(): Promise<{ message: string }> {
    return this.request('/enterprise/sync', { method: 'POST' })
  }

  async registerTrial(email: string): Promise<{ message: string }> {
    return this.request('/enterprise/register', {
      method: 'POST',
      body: JSON.stringify({ email }),
    })
  }
}

export const api = new ApiClient()
