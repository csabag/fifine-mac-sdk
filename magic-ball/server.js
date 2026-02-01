const http = require('http');
const https = require('https');

const OPENAI_API_KEY = process.env.OPENAI_API_KEY;
const PORT = process.env.PORT || 8765;

if (!OPENAI_API_KEY) {
    console.error('❌ Error: OPENAI_API_KEY environment variable is not set');
    console.error('Usage: OPENAI_API_KEY=your-key-here node server.js');
    process.exit(1);
}

const responses = {
    certain: [
        "It is certain",
        "Without a doubt", 
        "Yes, definitely",
        "You may rely on it",
        "As I see it, yes"
    ],
    likely: [
        "Most likely",
        "Outlook good",
        "Signs point to yes",
        "Yes",
        "Looks promising"
    ],
    uncertain: [
        "Reply hazy, try again",
        "Ask again later",
        "Better not tell you now",
        "Cannot predict now",
        "Concentrate and ask again"
    ],
    unlikely: [
        "Don't count on it",
        "My reply is no",
        "My sources say no",
        "Outlook not so good",
        "Very doubtful"
    ],
    impossible: [
        "Definitely not",
        "Absolutely not",
        "No way",
        "Not a chance",
        "Impossible"
    ]
};

async function analyzeQuestionWithAI(question) {
    return new Promise((resolve, reject) => {
        const payload = JSON.stringify({
            model: "gpt-4o-mini",
            messages: [{
                role: "system",
                content: `You are a mystical oracle analyzing questions to determine their likelihood of being "yes". 
                
Analyze the question and respond with ONLY a JSON object in this exact format:
{"probability": <number 0-100>, "reasoning": "<brief explanation>"}

Guidelines:
- 95-100: Nearly certain things (sun rising, basic facts, inevitable events)
- 75-94: Very likely (probable outcomes, reasonable expectations)
- 50-74: Possible/likely (could go either way, moderate chance)
- 25-49: Uncertain/unlikely (not impossible but challenging)
- 10-24: Very unlikely (possible but improbable)
- 0-9: Impossible/absurd (defies physics, logic, or reality)

Consider context, feasibility, and common sense. Be realistic but not overly pessimistic.`
            }, {
                role: "user",
                content: question
            }],
            temperature: 0.7,
            max_tokens: 150
        });

        const options = {
            hostname: 'api.openai.com',
            path: '/v1/chat/completions',
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${OPENAI_API_KEY}`,
                'Content-Length': Buffer.byteLength(payload)
            }
        };

        const req = https.request(options, (res) => {
            let data = '';
            
            res.on('data', (chunk) => {
                data += chunk;
            });
            
            res.on('end', () => {
                try {
                    const response = JSON.parse(data);
                    if (response.error) {
                        reject(new Error(response.error.message));
                        return;
                    }
                    
                    const content = response.choices[0].message.content;
                    const analysis = JSON.parse(content);
                    
                    let category;
                    const prob = analysis.probability;
                    if (prob >= 95) category = 'certain';
                    else if (prob >= 75) category = 'likely';
                    else if (prob >= 50) category = 'uncertain';
                    else if (prob >= 25) category = 'unlikely';
                    else category = 'impossible';
                    
                    const responseList = responses[category];
                    const answer = responseList[Math.floor(Math.random() * responseList.length)];
                    
                    resolve({
                        answer,
                        probability: Math.round(prob),
                        reasoning: analysis.reasoning,
                        category
                    });
                } catch (err) {
                    reject(err);
                }
            });
        });
        
        req.on('error', (err) => {
            reject(err);
        });
        
        req.write(payload);
        req.end();
    });
}

const server = http.createServer(async (req, res) => {
    // CORS headers
    res.setHeader('Access-Control-Allow-Origin', '*');
    res.setHeader('Access-Control-Allow-Methods', 'GET, POST, OPTIONS');
    res.setHeader('Access-Control-Allow-Headers', 'Content-Type');
    
    if (req.method === 'OPTIONS') {
        res.writeHead(200);
        res.end();
        return;
    }
    
    if (req.method === 'POST' && req.url === '/analyze') {
        let body = '';
        
        req.on('data', chunk => {
            body += chunk.toString();
        });
        
        req.on('end', async () => {
            try {
                const { question } = JSON.parse(body);
                
                if (!question || question.trim() === '') {
                    res.writeHead(400, { 'Content-Type': 'application/json' });
                    res.end(JSON.stringify({ error: 'Question is required' }));
                    return;
                }
                
                console.log(`Analyzing: "${question}"`);
                const result = await analyzeQuestionWithAI(question);
                console.log(`Result: ${result.answer} (${result.probability}%) - ${result.reasoning}`);
                
                res.writeHead(200, { 'Content-Type': 'application/json' });
                res.end(JSON.stringify(result));
            } catch (err) {
                console.error('Error:', err);
                res.writeHead(500, { 'Content-Type': 'application/json' });
                res.end(JSON.stringify({ error: err.message }));
            }
        });
    } else {
        res.writeHead(404);
        res.end();
    }
});

server.listen(PORT, () => {
    console.log(`🔮 Magic 8-Ball AI Server running on http://localhost:${PORT}`);
    console.log(`Ready to analyze questions with GPT-4!`);
});
