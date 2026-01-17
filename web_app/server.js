const express = require('express');
const axios = require('axios');
const path = require('path');
const app = express();
const PORT = 3000;
const DB_URL = 'http://localhost:8080/query';

app.use(express.static('public'));
app.use(express.json());

// Proxy endpoint to talk to Rust DB
app.post('/api/proxy', async (req, res) => {
    try {
        const { query } = req.body;
        console.log(`Executing: ${query}`);
        const response = await axios.post(DB_URL, { query });
        res.json(response.data);
    } catch (error) {
        console.error('DB Connection Error:', error.message);
        res.status(500).json({ error: 'Failed to connect to Rust DB' });
    }
});

// Setup DB (Run once)
app.get('/api/init', async (req, res) => {
    try {
        await axios.post(DB_URL, { 
            query: "CREATE TABLE tasks ( id INT , content TEXT , done BOOL )" 
        });
        res.json({ message: 'Table initialized' });
    } catch (error) {
        // Table might already exist
        res.json({ message: 'Initialization skipped (or failed)' });
    }
});

app.listen(PORT, () => {
    console.log(`Web App running at http://localhost:${PORT}`);
    console.log(`Ensure Rust DB is running on port 8080`);
});
