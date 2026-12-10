package onepassword

import (
	"context"
	"encoding/json"
	"os"
	"reflect"
	"strings"
	"testing"

	"github.com/1password/onepassword-sdk-go/internal"
)

type fixtureScenario struct {
	Method   string            `json:"method"`
	Case     string            `json:"case"`
	Args     []json.RawMessage `json:"args"`
	Response json.RawMessage   `json:"response"`
}

type fixtureTransport struct {
	request  json.RawMessage
	response json.RawMessage
}

func (*fixtureTransport) InitClient(context.Context, []byte) ([]byte, error) {
	panic("fixture probe attempted authentication")
}

func (*fixtureTransport) ReleaseClient([]byte) {}

func (m *fixtureTransport) Invoke(_ context.Context, request []byte) ([]byte, error) {
	if m.request != nil {
		panic("unexpected second invocation")
	}
	m.request = append(json.RawMessage(nil), request...)
	return m.response, nil
}

func TestWireFixtures(t *testing.T) {
	data, err := os.ReadFile("scenarios.json")
	if err != nil {
		t.Fatal(err)
	}
	var scenarios []fixtureScenario
	if err := json.Unmarshal(data, &scenarios); err != nil {
		t.Fatal(err)
	}

	requests := make([]json.RawMessage, 0, len(scenarios))
	for _, scenario := range scenarios {
		t.Run(scenario.Method+"/"+scenario.Case, func(t *testing.T) {
			mock := &fixtureTransport{response: scenario.Response}
			client := &internal.InnerClient{ID: 1, Core: internal.CoreWrapper{InnerCore: mock}}
			service := reflect.ValueOf(NewItemsSource(client))
			method := strings.TrimPrefix(scenario.Method, "Items")
			if strings.HasPrefix(scenario.Method, "Vaults") {
				service = reflect.ValueOf(NewVaultsSource(client))
				method = strings.TrimPrefix(scenario.Method, "Vaults")
			}
			fn := service.MethodByName(method)
			if !fn.IsValid() {
				t.Fatal("SDK method unavailable")
			}
			args := []reflect.Value{reflect.ValueOf(context.Background())}
			for i, input := range scenario.Args {
				index := i + 1
				signature := fn.Type()
				var target reflect.Type
				if signature.IsVariadic() && index >= signature.NumIn()-1 {
					target = signature.In(signature.NumIn() - 1).Elem()
				} else {
					target = signature.In(index)
				}
				value := reflect.New(target)
				if err := json.Unmarshal(input, value.Interface()); err != nil {
					t.Fatal(err)
				}
				args = append(args, value.Elem())
			}
			results := fn.Call(args)
			if err := results[len(results)-1].Interface(); err != nil {
				t.Fatal(err)
			}
			if !json.Valid(mock.request) {
				t.Fatal("no invocation captured")
			}
			requests = append(requests, mock.request)
		})
	}
	if t.Failed() {
		return
	}
	data, err = json.Marshal(requests)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile("requests.json", data, 0600); err != nil {
		t.Fatal(err)
	}
}
