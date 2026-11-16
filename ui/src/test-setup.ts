// O React 19 avisa sem isto ao usar `act` fora do runtime de teste dele.
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
