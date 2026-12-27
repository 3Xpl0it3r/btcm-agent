
## Agent运行机制
&emsp;伪代码如下v1版本,当前最精简的方式来运行
```go
func agent_run(system_prompts: String, input: String) {
	history := []Message{}

	// 有 session 加载 session
	if get_session(session_id) {
		history = session.load()
		history.append(input)
	} else {
		// 将用户问题追加到 session 里面，系统提示词是固定的，不需要加载到 session 里面，
		// 但是用户记忆啥的需要加载到记忆里面
		var memory_prompts = load_memory().to_prompts()
		session.append(memory_prompts, input)
		// 加载记忆转换成 prompts
		history = [system_prompts, memory_prompts, input_message]
	}

	for step := range max_steps {
		var output = call_llm()
		if output.is_result() {
			// 如果有结果，则压缩本轮的 session，用用户问题和答案存放到 session 里面
			session.update(session_id, [question, answer])
			return
		}

		var tool_result = call_tool()
		step_history = []Message
		// 工具调用成功保存 session
		session_append(step_history)
		history = append(history, step_history)
	}
}
```
