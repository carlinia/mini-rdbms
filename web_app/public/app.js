const taskInput = document.getElementById('taskInput');
const addBtn = document.getElementById('addBtn');
const taskList = document.getElementById('taskList');
const statusLog = document.getElementById('statusLog');

// Generate a random ID for simplicity
const generateId = () => Math.floor(Math.random() * 100000);

async function executeSQL(query) {
    statusLog.innerText = `Executing: ${query}...`;
    try {
        const res = await fetch('/api/proxy', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ query })
        });
        const data = await res.json();

        if (data.error) {
            statusLog.innerText = `Error: ${data.error}`;
            return null;
        }
        statusLog.innerText = `Success`;
        return data.result;
    } catch (e) {
        statusLog.innerText = `Network Error: ${e.message}`;
        return null;
    }
}

async function loadTasks() {
    taskList.innerHTML = '';
    const result = await executeSQL("SELECT * FROM tasks");
    if (!result || result.includes("No rows")) return;

    // Result format: [Int(123), Text("Title"), Bool(false)]
    const lines = result.trim().split('\n');
    lines.forEach(line => {
        // Regex to parse: Int(123) ... Text("...") ... Bool(true/false)
        const idMatch = line.match(/Int\((\d+)\)/);
        const textMatch = line.match(/Text\("(.*)"\)/);
        const boolMatch = line.match(/Bool\((true|false)\)/);

        if (idMatch && textMatch && boolMatch) {
            const id = idMatch[1];
            const text = textMatch[1];
            const isDone = boolMatch[1] === 'true';

            createTaskElement(id, text, isDone);
        }
    });
}

function createTaskElement(id, text, isDone) {
    const li = document.createElement('li');
    if (isDone) li.classList.add('done');

    const span = document.createElement('span');
    span.textContent = text;
    span.onclick = () => toggleTask(id, isDone); // Click to toggle

    const delBtn = document.createElement('button');
    delBtn.textContent = '×';
    delBtn.className = 'delete-btn';
    delBtn.onclick = (e) => {
        e.stopPropagation();
        deleteTask(id);
    };

    li.appendChild(span);
    li.appendChild(delBtn);
    taskList.appendChild(li);
}

async function toggleTask(id, currentStatus) {
    // Toggle Boolean logic
    const newStatus = !currentStatus ? 'TRUE' : 'FALSE';
    await executeSQL(`UPDATE tasks SET done = ${newStatus} WHERE id = ${id}`);
    loadTasks();
}

async function deleteTask(id) {
    await executeSQL(`DELETE FROM tasks WHERE id = ${id}`);
    loadTasks();
}

addBtn.addEventListener('click', async () => {
    const text = taskInput.value;
    if (!text) return;

    const id = generateId();
    const query = `INSERT INTO tasks VALUES ( ${id} , "${text}" , FALSE )`;

    await executeSQL(query);
    taskInput.value = '';
    loadTasks();
});

// Allow pressing Enter to add task
taskInput.addEventListener('keypress', (e) => {
    if (e.key === 'Enter') {
        addBtn.click();
    }
});

// Init
(async () => {
    await fetch('/api/init');
    loadTasks();
})();
